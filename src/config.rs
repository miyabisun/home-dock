//! Declarative YAML configuration for Home Dock services, health probes, metrics and actions.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;

pub const DEFAULT_TITLE: &str = "Home Dock";
pub const DEFAULT_POLL_SECONDS: u64 = 15;
pub const MIN_POLL_SECONDS: u64 = 5;
pub const DEFAULT_TIMEOUT_MS: u64 = 2500;
pub const MIN_TIMEOUT_MS: u64 = 200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub title: String,
    pub poll_seconds: u64,
    pub timeout_ms: u64,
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
    groups: Vec<RawGroup>,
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

fn validate_icon_url(url: &str, what: &str) -> Result<(), String> {
    if url.starts_with('/') && url.len() > 1 && !url.chars().any(char::is_whitespace) {
        return Ok(());
    }
    validate_http_url(url, what)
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
    if let Some(icon_url) = &rs.icon_url {
        validate_icon_url(icon_url, &format!("{ctx}.icon_url"))?;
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
}
