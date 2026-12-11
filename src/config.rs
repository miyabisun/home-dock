//! Declarative YAML configuration for Home Dock services, health probes, metrics and actions.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;

pub const DEFAULT_TITLE: &str = "Home Dock";
pub const DEFAULT_POLL_SECONDS: u64 = 15;
pub const MIN_POLL_SECONDS: u64 = 5;
pub const DEFAULT_TIMEOUT_MS: u64 = 2500;
pub const MIN_TIMEOUT_MS: u64 = 200;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ServerSpec {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub note: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub addresses: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ResolvedEndpoints {
    pub server: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub https_port: Option<u16>,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub https_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcp_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub title: String,
    pub poll_seconds: u64,
    pub timeout_ms: u64,
    pub default_host: Option<String>,
    pub servers: Vec<ServerSpec>,
    pub groups: Vec<Group>,
}

impl Config {
    #[must_use]
    pub fn service(&self, id: &str) -> Option<&Service> {
        self.groups
            .iter()
            .flat_map(|group| &group.services)
            .find(|service| service.id == id)
    }

    #[must_use]
    pub fn server_spec(&self, id: &str) -> Option<&ServerSpec> {
        self.servers.iter().find(|server| server.id == id)
    }

    #[must_use]
    pub fn server_addresses(&self, server_id: &str) -> Vec<String> {
        self.server_spec(server_id)
            .filter(|server| !server.addresses.is_empty())
            .map_or_else(|| vec![server_id.to_owned()], |s| s.addresses.clone())
    }

    fn match_declared_server(&self, host: &str) -> Option<&str> {
        self.servers
            .iter()
            .find(|server| {
                server.id.eq_ignore_ascii_case(host)
                    || server
                        .addresses
                        .iter()
                        .any(|addr| addr.eq_ignore_ascii_case(host))
            })
            .map(|server| server.id.as_str())
    }

    #[must_use]
    pub fn resolved_server_id(&self, service: &Service) -> String {
        if let Some(server) = &service.server {
            return server.clone();
        }
        if let Some(host) = &service.link.host {
            return self.match_declared_server(host).unwrap_or(host).to_owned();
        }
        if let Some(href) = &service.link.href
            && let Some(parsed) = parse_http_url(href)
        {
            return self
                .match_declared_server(parsed.host)
                .unwrap_or(parsed.host)
                .to_owned();
        }
        self.default_host
            .clone()
            .unwrap_or_else(|| "local".to_owned())
    }

    #[must_use]
    pub fn resolve_endpoints(&self, service: &Service) -> ResolvedEndpoints {
        let server = self.resolved_server_id(service);
        if let Some(href) = &service.link.href {
            let parsed = parse_http_url(href);
            let port = parsed.as_ref().and_then(|u| u.port);
            let mcp_url = service.mcp.as_deref().map(|mcp| {
                if mcp.starts_with("http://") || mcp.starts_with("https://") {
                    mcp.to_owned()
                } else if let Some(u) = &parsed {
                    format!("{}{mcp}", u.origin)
                } else {
                    format!("{}{mcp}", href.trim_end_matches('/'))
                }
            });
            return ResolvedEndpoints {
                server,
                port,
                https_port: None,
                url: href.clone(),
                https_url: None,
                mcp_url,
            };
        }

        let addresses = self.server_addresses(&server);
        let host = service
            .link
            .host
            .as_deref()
            .or_else(|| addresses.first().map(String::as_str))
            .unwrap_or(&server);
        let port = service.link.port;
        let https_port = service.link.https_port;
        let http_origin = format_origin("http", host, port.unwrap_or(80), 80);
        let url = format!("{http_origin}/");
        let https_url = https_port.map(|p| format!("{}/", format_origin("https", host, p, 443)));
        let mcp_url = service.mcp.as_deref().map(|mcp| {
            if mcp.starts_with("http://") || mcp.starts_with("https://") {
                mcp.to_owned()
            } else {
                format!("{http_origin}{mcp}")
            }
        });
        ResolvedEndpoints {
            server,
            port,
            https_port,
            url,
            https_url,
            mcp_url,
        }
    }
}

struct ParsedHttpUrl<'a> {
    origin: String,
    host: &'a str,
    port: Option<u16>,
}

fn format_origin(scheme: &str, host: &str, port: u16, default_port: u16) -> String {
    if port == default_port {
        format!("{scheme}://{host}")
    } else {
        format!("{scheme}://{host}:{port}")
    }
}

fn parse_http_url(url: &str) -> Option<ParsedHttpUrl<'_>> {
    let (scheme, rest) = if let Some(tail) = url.strip_prefix("https://") {
        ("https", tail)
    } else if let Some(tail) = url.strip_prefix("http://") {
        ("http", tail)
    } else {
        return None;
    };
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    let host_port = authority.rsplit_once('@').map_or(authority, |(_, hp)| hp);
    if host_port.is_empty() {
        return None;
    }
    let (host, port) = if let Some(bracketed) = host_port.strip_prefix('[') {
        let end = bracketed.find(']')?;
        let host = &bracketed[..end];
        let after = &bracketed[end + 1..];
        let port = after.strip_prefix(':').and_then(|p| p.parse::<u16>().ok());
        (host, port)
    } else if let Some((h, p)) = host_port.rsplit_once(':') {
        (h, p.parse::<u16>().ok())
    } else {
        (host_port, None)
    };
    Some(ParsedHttpUrl {
        origin: format!("{scheme}://{host_port}"),
        host,
        port,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupKind {
    #[default]
    Apps,
    Studio,
    Monitor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    Default,
    Teal,
    Rose,
    Amber,
    Blue,
    Slate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub id: String,
    pub title: String,
    pub kind: GroupKind,
    pub tab: Option<String>,
    pub zone: Option<String>,
    pub tone: Option<Tone>,
    pub badge: Option<String>,
    pub services: Vec<Service>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Service {
    pub id: String,
    pub name: String,
    pub note: String,
    pub server: Option<String>,
    pub mcp: Option<String>,
    pub icon: Option<String>,
    pub icon_url: Option<String>,
    pub pinned: bool,
    pub tone: Option<Tone>,
    pub badge: Option<String>,
    pub link: Link,
    pub health: Option<HealthCheck>,
    pub metrics: Vec<MetricSource>,
    pub actions: Vec<ActionSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub https_port: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthCheck {
    pub url: String,
    pub fields: Vec<FieldSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetricSource {
    pub name: String,
    pub url: String,
    pub fields: Vec<FieldSpec>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldFormat {
    #[default]
    Raw,
    BytesGb,
    BytesMib,
    BoolJa,
    ArrayLen,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldSpec {
    pub label: String,
    pub pointer: String,
    pub format: FieldFormat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ActionMethod {
    Post,
    Put,
    Delete,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionSpec {
    pub id: String,
    pub label: String,
    pub method: ActionMethod,
    pub url: String,
    pub json: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExtractedField {
    pub label: String,
    pub value: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConfig {
    title: Option<String>,
    poll_seconds: Option<u64>,
    timeout_ms: Option<u64>,
    default_host: Option<String>,
    #[serde(default)]
    servers: Vec<RawServer>,
    groups: Vec<RawGroup>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawServer {
    id: String,
    name: Option<String>,
    #[serde(default)]
    note: String,
    #[serde(default)]
    addresses: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawGroup {
    id: String,
    title: String,
    #[serde(default)]
    kind: GroupKind,
    tab: Option<String>,
    zone: Option<String>,
    tone: Option<Tone>,
    badge: Option<String>,
    services: Vec<RawService>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawService {
    id: String,
    name: String,
    #[serde(default)]
    note: String,
    server: Option<String>,
    mcp: Option<String>,
    icon: Option<String>,
    icon_url: Option<String>,
    #[serde(default)]
    pinned: bool,
    tone: Option<Tone>,
    badge: Option<String>,
    link: Link,
    health: Option<RawHealthCheck>,
    #[serde(default)]
    metrics: Vec<RawMetricSource>,
    #[serde(default)]
    actions: Vec<RawActionSpec>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawHealthCheck {
    url: String,
    #[serde(default)]
    fields: Vec<RawFieldSpec>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMetricSource {
    name: Option<String>,
    url: String,
    #[serde(default)]
    fields: Vec<RawFieldSpec>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFieldSpec {
    label: String,
    pointer: String,
    #[serde(default)]
    format: FieldFormat,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawActionSpec {
    id: String,
    label: String,
    method: ActionMethod,
    url: String,
    json: Option<Value>,
}

fn validate_id(id: &str, what: &str) -> Result<(), String> {
    let mut chars = id.chars();
    let ok = chars
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if ok {
        Ok(())
    } else {
        Err(format!(
            "{what} id {id:?} must contain only lower-case letters, digits, and '-'"
        ))
    }
}

fn validate_http_url(url: &str, what: &str) -> Result<(), String> {
    let rest = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"));
    if rest.is_some_and(|tail| !tail.is_empty() && !tail.chars().any(char::is_whitespace)) {
        Ok(())
    } else {
        Err(format!("{what} {url:?} must be an http:// or https:// URL"))
    }
}

fn validate_path_or_http_url(url: &str, what: &str) -> Result<(), String> {
    if url.starts_with('/') && url.len() > 1 && !url.chars().any(char::is_whitespace) {
        return Ok(());
    }
    validate_http_url(url, what)
}

fn validate_host_token(host: &str, what: &str) -> Result<(), String> {
    if host.is_empty() || host.chars().any(char::is_whitespace) {
        return Err(format!("{what}: {host:?} is invalid"));
    }
    Ok(())
}

fn parse_servers(raw: Vec<RawServer>) -> Result<Vec<ServerSpec>, String> {
    let mut ids = HashSet::new();
    let mut servers = Vec::with_capacity(raw.len());
    for (si, rs) in raw.into_iter().enumerate() {
        let ctx = format!("servers[{si}]");
        validate_id(&rs.id, &ctx)?;
        if !ids.insert(rs.id.clone()) {
            return Err(format!("server {:?} is listed twice", rs.id));
        }
        let mut addresses = Vec::with_capacity(rs.addresses.len());
        for (ai, addr) in rs.addresses.into_iter().enumerate() {
            validate_host_token(&addr, &format!("{ctx}.addresses[{ai}]"))?;
            addresses.push(addr);
        }
        let name = rs
            .name
            .map(|n| n.trim().to_owned())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| rs.id.clone());
        servers.push(ServerSpec {
            id: rs.id,
            name,
            note: rs.note,
            addresses,
        });
    }
    Ok(servers)
}

fn normalize_badge(badge: Option<String>) -> Option<String> {
    badge.map(|b| b.trim().to_owned()).filter(|b| !b.is_empty())
}

fn validate_fields(raw: Vec<RawFieldSpec>, context: &str) -> Result<Vec<FieldSpec>, String> {
    raw.into_iter()
        .enumerate()
        .map(|(i, f)| {
            if f.label.trim().is_empty() {
                return Err(format!("{context}.fields[{i}]: label must not be empty"));
            }
            if !f.pointer.is_empty() && !f.pointer.starts_with('/') {
                return Err(format!(
                    "{context}.fields[{i}]: pointer {:?} must be empty or start with '/'",
                    f.pointer
                ));
            }
            Ok(FieldSpec {
                label: f.label,
                pointer: f.pointer,
                format: f.format,
            })
        })
        .collect()
}

fn validate_link(link: &Link, context: &str) -> Result<(), String> {
    if let Some(href) = &link.href {
        validate_http_url(href, &format!("{context}.link.href"))?;
        return Ok(());
    }
    if link.port.is_none() {
        return Err(format!("{context}.link: specify either `href` or `port`"));
    }
    if let Some(host) = &link.host
        && (host.is_empty() || host.chars().any(char::is_whitespace))
    {
        return Err(format!("{context}.link.host: {host:?} is invalid"));
    }
    Ok(())
}

fn parse_service(
    gi: usize,
    si: usize,
    rs: RawService,
    service_ids: &mut HashSet<String>,
) -> Result<Service, String> {
    let ctx = format!("groups[{gi}].services[{si}] ({})", rs.id);
    validate_id(&rs.id, &format!("groups[{gi}].services[{si}]"))?;
    if !service_ids.insert(rs.id.clone()) {
        return Err(format!("service {:?} is listed twice", rs.id));
    }
    if rs.name.trim().is_empty() {
        return Err(format!("{ctx}: name must not be empty"));
    }
    if let Some(server) = &rs.server {
        validate_id(server, &format!("{ctx}.server"))?;
    }
    if let Some(mcp) = &rs.mcp {
        validate_path_or_http_url(mcp, &format!("{ctx}.mcp"))?;
    }
    if let Some(icon_url) = &rs.icon_url {
        validate_path_or_http_url(icon_url, &format!("{ctx}.icon_url"))?;
    }
    validate_link(&rs.link, &ctx)?;
    let health = match rs.health {
        Some(h) => {
            validate_http_url(&h.url, &format!("{ctx}.health.url"))?;
            let fields = validate_fields(h.fields, &format!("{ctx}.health"))?;
            Some(HealthCheck { url: h.url, fields })
        }
        None => None,
    };
    let mut metrics = Vec::with_capacity(rs.metrics.len());
    for (mi, rm) in rs.metrics.into_iter().enumerate() {
        let mctx = format!("{ctx}.metrics[{mi}]");
        validate_http_url(&rm.url, &format!("{mctx}.url"))?;
        let fields = validate_fields(rm.fields, &mctx)?;
        let name = rm
            .name
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| rm.url.clone());
        metrics.push(MetricSource {
            name,
            url: rm.url,
            fields,
        });
    }
    let mut action_ids = HashSet::new();
    let mut actions = Vec::with_capacity(rs.actions.len());
    for (ai, ra) in rs.actions.into_iter().enumerate() {
        let actx = format!("{ctx}.actions[{ai}]");
        validate_id(&ra.id, &actx)?;
        if !action_ids.insert(ra.id.clone()) {
            return Err(format!("{ctx}: action {:?} is listed twice", ra.id));
        }
        if ra.label.trim().is_empty() {
            return Err(format!("{actx}: label must not be empty"));
        }
        validate_http_url(&ra.url, &format!("{actx}.url"))?;
        actions.push(ActionSpec {
            id: ra.id,
            label: ra.label,
            method: ra.method,
            url: ra.url,
            json: ra.json,
        });
    }
    Ok(Service {
        id: rs.id,
        name: rs.name,
        note: rs.note,
        server: rs.server,
        mcp: rs.mcp,
        icon: rs.icon,
        icon_url: rs.icon_url,
        pinned: rs.pinned,
        tone: rs.tone,
        badge: normalize_badge(rs.badge),
        link: rs.link,
        health,
        metrics,
        actions,
    })
}

/// Parses and validates a `dock.yaml` document.
///
/// # Errors
/// Returns a descriptive validation error naming the invalid group, service, or field.
pub fn parse(yaml: &str) -> Result<Config, String> {
    let raw: RawConfig = serde_norway::from_str(yaml).map_err(|e| e.to_string())?;
    if raw.groups.is_empty() {
        return Err("groups: the file needs at least one group".into());
    }
    let poll_seconds = raw
        .poll_seconds
        .unwrap_or(DEFAULT_POLL_SECONDS)
        .max(MIN_POLL_SECONDS);
    let timeout_ms = raw
        .timeout_ms
        .unwrap_or(DEFAULT_TIMEOUT_MS)
        .max(MIN_TIMEOUT_MS);
    if let Some(default_host) = &raw.default_host {
        validate_host_token(default_host, "default_host")?;
    }
    let servers = parse_servers(raw.servers)?;
    let mut group_ids = HashSet::new();
    let mut service_ids = HashSet::new();
    let mut groups = Vec::with_capacity(raw.groups.len());

    for (gi, rg) in raw.groups.into_iter().enumerate() {
        validate_id(&rg.id, &format!("groups[{gi}]"))?;
        if !group_ids.insert(rg.id.clone()) {
            return Err(format!("group {:?} is listed twice", rg.id));
        }
        if let Some(tab) = &rg.tab {
            validate_id(tab, &format!("groups[{gi}].tab"))?;
        }
        if let Some(zone) = &rg.zone {
            validate_id(zone, &format!("groups[{gi}].zone"))?;
        }
        let mut services = Vec::with_capacity(rg.services.len());
        for (si, rs) in rg.services.into_iter().enumerate() {
            services.push(parse_service(gi, si, rs, &mut service_ids)?);
        }
        groups.push(Group {
            id: rg.id,
            title: rg.title,
            kind: rg.kind,
            tab: rg.tab,
            zone: rg.zone,
            tone: rg.tone,
            badge: normalize_badge(rg.badge),
            services,
        });
    }

    Ok(Config {
        title: raw
            .title
            .filter(|t| !t.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_TITLE.to_owned()),
        poll_seconds,
        timeout_ms,
        default_host: raw.default_host,
        servers,
        groups,
    })
}

/// Extracts and formats a single metric field from a JSON payload via RFC 6901 pointer.
#[must_use]
pub fn extract_field(body: &Value, spec: &FieldSpec) -> Option<ExtractedField> {
    let target = if spec.pointer.is_empty() {
        body
    } else {
        body.pointer(&spec.pointer)?
    };
    let formatted = format_value(target, spec.format)?;
    Some(ExtractedField {
        label: spec.label.clone(),
        value: formatted,
    })
}

fn format_value(value: &Value, format: FieldFormat) -> Option<String> {
    match format {
        FieldFormat::Raw => match value {
            Value::Null => None,
            Value::Bool(b) => Some(b.to_string()),
            Value::Number(n) => Some(n.to_string()),
            Value::String(s) => Some(s.clone()),
            Value::Array(a) => Some(a.len().to_string()),
            Value::Object(_) => Some(value.to_string()),
        },
        FieldFormat::BytesGb => {
            let bytes = value.as_f64()?;
            let gib = bytes / (1024.0 * 1024.0 * 1024.0);
            Some(format!("{gib:.1} GB"))
        }
        FieldFormat::BytesMib => {
            let bytes = value.as_u64()?;
            Some(format!("{} MiB", bytes / (1024 * 1024)))
        }
        FieldFormat::BoolJa => {
            let flag = value.as_bool()?;
            Some(if flag { "はい" } else { "いいえ" }.to_owned())
        }
        FieldFormat::ArrayLen => Some(value.as_array()?.len().to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const SAMPLE: &str = r"
title: My Dock
poll_seconds: 10
timeout_ms: 2000
groups:
  - id: core
    title: Core
    services:
      - id: video-desk
        name: Video Desk
        note: Video generator
        icon: film
        link:
          host: agent-hub
          port: 5018
        health:
          url: http://127.0.0.1:5018/api/health
        metrics:
          - name: queue
            url: http://127.0.0.1:5018/api/hold
            fields:
              - label: 生成中
                pointer: /making
              - label: 停止中
                pointer: /held
                format: bool_ja
        actions:
          - id: free
            label: 解放
            method: POST
            url: http://127.0.0.1:8188/free
            json: {unload_models: true}
  - id: tailnet
    title: Tailscale
    services:
      - id: youtube
        name: YouTube
        link:
          href: https://youtube.example.com/
";

    #[test]
    fn parses_valid_dock_yaml_with_defaults_and_groups() {
        let cfg = parse(SAMPLE).unwrap();
        assert_eq!(cfg.title, "My Dock", "explicit title");
        assert_eq!(cfg.poll_seconds, 10, "explicit poll_seconds");
        assert_eq!(cfg.timeout_ms, 2000, "explicit timeout_ms");
        assert_eq!(cfg.groups.len(), 2, "two groups");
        let svc = &cfg.groups[0].services[0];
        assert_eq!(svc.id, "video-desk", "service id");
        assert_eq!(svc.link.host.as_deref(), Some("agent-hub"), "link host");
        assert_eq!(svc.link.port, Some(5018), "link port");
        assert_eq!(svc.actions.len(), 1, "one action");
        assert_eq!(svc.actions[0].method, ActionMethod::Post, "action method");
        assert_eq!(
            cfg.groups[1].services[0].link.href.as_deref(),
            Some("https://youtube.example.com/"),
            "external href"
        );
        assert_eq!(cfg.groups[0].kind, GroupKind::Apps, "default group kind");
        assert!(!svc.pinned, "default pinned is false");
    }

    #[test]
    fn parses_extended_group_and_service_metadata() {
        let yaml = r"
groups:
  - id: studio-main
    title: 通常スタジオ
    kind: studio
    tab: home
    zone: main
    tone: teal
    badge: MAIN
    services:
      - id: image-desk
        name: Image Desk
        pinned: true
        tone: teal
        badge: v2
        icon_url: https://example.com/favicon.svg
        link: { host: agent-hub, port: 5020 }
  - id: infra
    title: GPU 監視
    kind: monitor
    tab: monitor
    services:
      - id: comfy
        name: ComfyUI
        icon_url: /icon.svg
        link: { host: agent-hub, port: 8188 }
  - id: dev-agents
    title: 開発・エージェント
    kind: apps
    tab: dev
    services:
      - id: agent-talk
        name: Agent Talk
        link: { host: agent-hub, port: 5002 }
";
        let cfg = parse(yaml).expect("valid extended yaml");
        let g0 = &cfg.groups[0];
        assert_eq!(g0.kind, GroupKind::Studio);
        assert_eq!(g0.tab.as_deref(), Some("home"));
        assert_eq!(g0.zone.as_deref(), Some("main"));
        assert_eq!(g0.tone, Some(Tone::Teal));
        assert_eq!(g0.badge.as_deref(), Some("MAIN"));
        let s0 = &g0.services[0];
        assert!(s0.pinned);
        assert_eq!(s0.tone, Some(Tone::Teal));
        assert_eq!(s0.badge.as_deref(), Some("v2"));
        assert_eq!(
            s0.icon_url.as_deref(),
            Some("https://example.com/favicon.svg")
        );
        assert_eq!(cfg.groups[1].kind, GroupKind::Monitor);
        assert_eq!(
            cfg.groups[1].services[0].icon_url.as_deref(),
            Some("/icon.svg")
        );
        assert_eq!(cfg.groups[2].tab.as_deref(), Some("dev"));
    }

    #[test]
    fn rejects_invalid_ids_urls_pointers_and_duplicates() {
        for (yaml, needle) in [
            ("groups: []", "at least one group"),
            (
                "groups: [{id: g, title: G, services: [{id: a, name: A, link: {port: 80}}, {id: a, name: B, link: {port: 81}}]}]",
                "listed twice",
            ),
            (
                "groups: [{id: g, title: G, services: [{id: Bad Id, name: A, link: {port: 80}}]}]",
                "Bad Id",
            ),
            (
                "groups: [{id: g, title: G, services: [{id: a, name: A, link: {}}]}]",
                "link",
            ),
            (
                "groups: [{id: g, title: G, services: [{id: a, name: A, link: {href: \"javascript:alert(1)\"}}]}]",
                "http",
            ),
            (
                "groups: [{id: g, title: G, services: [{id: a, name: A, link: {port: 80}, health: {url: \"file:///etc/passwd\"}}]}]",
                "http",
            ),
            (
                "groups: [{id: g, title: G, services: [{id: a, name: A, link: {port: 80}, metrics: [{url: \"http://x/a\", fields: [{label: x, pointer: \"no-slash\"}]}]}]}]",
                "pointer",
            ),
            (
                "groups: [{id: g, title: G, services: [{id: a, name: A, link: {port: 80}, actions: [{id: x, label: X, method: POST, url: \"ftp://x/a\"}]}]}]",
                "http",
            ),
            (
                "groups: [{id: g, title: G, tab: \"Bad Tab\", services: [{id: a, name: A, link: {port: 80}}]}]",
                "tab",
            ),
            (
                "groups: [{id: g, title: G, zone: \"Bad Zone\", services: [{id: a, name: A, link: {port: 80}}]}]",
                "zone",
            ),
            (
                "groups: [{id: g, title: G, services: [{id: a, name: A, icon_url: \"javascript:alert(1)\", link: {port: 80}}]}]",
                "icon_url",
            ),
        ] {
            let err = parse(yaml).expect_err(yaml);
            assert!(err.contains(needle), "{yaml} => {err}");
        }
    }

    #[test]
    fn formats_extracted_json_fields_by_format_kind() {
        let body = json!({
            "making": 2,
            "held": true,
            "idle": false,
            "version": "0.45.4",
            "ram_free": 36_000_000_000_u64,
            "vram_free": 16_384 * 1024 * 1024_u64,
            "items": [1, 2, 3]
        });
        let check = |pointer: &str, format: FieldFormat, expected: &str| {
            let got = extract_field(
                &body,
                &FieldSpec {
                    label: "k".into(),
                    pointer: pointer.into(),
                    format,
                },
            )
            .expect(pointer);
            assert_eq!(got.value, expected, "{pointer} ({format:?})");
        };
        check("/making", FieldFormat::Raw, "2");
        check("/version", FieldFormat::Raw, "0.45.4");
        check("/held", FieldFormat::BoolJa, "はい");
        check("/idle", FieldFormat::BoolJa, "いいえ");
        check("/ram_free", FieldFormat::BytesGb, "33.5 GB");
        check("/vram_free", FieldFormat::BytesMib, "16384 MiB");
        check("/items", FieldFormat::ArrayLen, "3");
        assert_eq!(
            extract_field(
                &body,
                &FieldSpec {
                    label: "missing".into(),
                    pointer: "/nope".into(),
                    format: FieldFormat::Raw,
                }
            ),
            None,
            "missing pointer returns None"
        );
    }

    const SERVERS_SAMPLE: &str = r"
title: Home Dock
default_host: node-a
servers:
  - id: node-a
    name: node-a
    note: Primary host
    addresses:
      - node-a
      - 192.0.2.10
  - id: worker-b
    note: GPU worker host
    addresses:
      - worker-b
  - id: llm-box
    addresses:
      - llm-box
      - 192.0.2.20
  - id: edge-vps
    name: edge-vps (VPS)
    addresses:
      - edge-vps
groups:
  - id: core
    title: Core
    services:
      - id: task-server
        name: Task Server
        mcp: /mcp
        link: { port: 5005 }
      - id: agent-talk
        name: Agent Talk
        link: { host: worker-b, port: 5002, https_port: 8443 }
      - id: llama
        name: Llama
        link: { href: http://192.0.2.20:8000/ }
      - id: board
        name: Board
        server: node-a
        link: { href: https://board.example.com/ }
      - id: router
        name: Router
        server: worker-b
        mcp: /mcp
        link: { href: http://worker-b:8187/api/router/status }
      - id: custom-mcp
        name: Custom MCP
        mcp: https://mcp.example.com/v1
        link: { port: 80 }
";

    #[test]
    fn parses_servers_default_host_and_resolves_service_endpoints() {
        let cfg = parse(SERVERS_SAMPLE).expect("valid config with servers and mcp");
        assert_eq!(cfg.default_host.as_deref(), Some("node-a"), "default_host");
        assert_eq!(cfg.servers.len(), 4, "four declared servers");
        assert_eq!(
            cfg.servers[1].name, "worker-b",
            "server name defaults to id"
        );

        let task = cfg.resolve_endpoints(cfg.service("task-server").expect("task-server"));
        assert_eq!(task.server, "node-a", "falls back to default_host");
        assert_eq!(task.port, Some(5005), "port preserved");
        assert_eq!(task.url, "http://node-a:5005/", "url resolved");
        assert_eq!(
            task.mcp_url.as_deref(),
            Some("http://node-a:5005/mcp"),
            "relative mcp path resolved"
        );

        let agent_talk = cfg.resolve_endpoints(cfg.service("agent-talk").expect("agent-talk"));
        assert_eq!(agent_talk.server, "worker-b", "uses link.host");
        assert_eq!(agent_talk.url, "http://worker-b:5002/", "http url");
        assert_eq!(
            agent_talk.https_url.as_deref(),
            Some("https://worker-b:8443/"),
            "https url"
        );
        assert_eq!(agent_talk.mcp_url, None, "no mcp endpoint");

        let llama = cfg.resolve_endpoints(cfg.service("llama").expect("llama"));
        assert_eq!(
            llama.server, "llm-box",
            "href IP matches declared server address"
        );
        assert_eq!(llama.port, Some(8000), "port extracted from href");
        assert_eq!(llama.url, "http://192.0.2.20:8000/", "href preserved");

        let board = cfg.resolve_endpoints(cfg.service("board").expect("board"));
        assert_eq!(
            board.server, "node-a",
            "explicit server overrides href host"
        );
        assert_eq!(board.port, None, "no explicit port in https href");

        let router = cfg.resolve_endpoints(cfg.service("router").expect("router"));
        assert_eq!(
            router.mcp_url.as_deref(),
            Some("http://worker-b:8187/mcp"),
            "relative mcp resolves against href origin"
        );

        let custom = cfg.resolve_endpoints(cfg.service("custom-mcp").expect("custom-mcp"));
        assert_eq!(custom.url, "http://node-a/", "default port 80 omitted");
        assert_eq!(
            custom.mcp_url.as_deref(),
            Some("https://mcp.example.com/v1"),
            "absolute mcp url preserved"
        );
    }

    #[test]
    fn rejects_invalid_servers_default_host_and_mcp_values() {
        for (yaml, needle) in [
            (
                "default_host: \"bad host\"\ngroups: [{id: g, title: G, services: [{id: a, name: A, link: {port: 80}}]}]",
                "default_host",
            ),
            (
                "servers: [{id: Bad Id}]\ngroups: [{id: g, title: G, services: [{id: a, name: A, link: {port: 80}}]}]",
                "Bad Id",
            ),
            (
                "servers: [{id: s1}, {id: s1}]\ngroups: [{id: g, title: G, services: [{id: a, name: A, link: {port: 80}}]}]",
                "listed twice",
            ),
            (
                "servers: [{id: s1, addresses: [\"bad addr\"]}]\ngroups: [{id: g, title: G, services: [{id: a, name: A, link: {port: 80}}]}]",
                "addresses",
            ),
            (
                "groups: [{id: g, title: G, services: [{id: a, name: A, server: \"Bad Server\", link: {port: 80}}]}]",
                "server",
            ),
            (
                "groups: [{id: g, title: G, services: [{id: a, name: A, mcp: \"mcp\", link: {port: 80}}]}]",
                "mcp",
            ),
        ] {
            let err = parse(yaml).expect_err(yaml);
            assert!(err.contains(needle), "{yaml} => {err}");
        }
    }
}
