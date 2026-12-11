//! Streamable HTTP MCP endpoint (`/mcp`) exposing the server/app catalog and live health state.
use crate::{
    config::{Config, ExtractedField},
    probe::{
        ActionView, DockState, DockView, HealthStatus, ServiceDataView, SourceCapture, Summary,
    },
};
use axum::Router;
use rmcp::{
    ServerHandler,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, Implementation, ServerCapabilities, ServerConfig},
    schemars, tool, tool_handler, tool_router,
    transport::streamable_http_server::{
        StreamableHttpServerConfig, StreamableHttpService, session::never::NeverSessionManager,
    },
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::HashMap, sync::Arc};

const INSTRUCTIONS: &str = "Service catalog and live health monitor for the home network servers. \
Call dock_servers to see which server (host) runs which server applications, including host \
addresses, ports, HTTP/HTTPS URLs, MCP endpoint URLs, notes, and current health status. \
Filter with server, query (e.g. \"task-server\"), or mcp_only=true. \
Call dock_service with a service id to inspect detailed endpoints, metrics, and raw probe payloads.";

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ServersArgs {
    /// Filter to one server (host) by id, name, or address (case-insensitive, e.g. "homeserver").
    #[serde(default)]
    pub server: Option<String>,
    /// Case-insensitive substring matching service id, name, note, group, server, port, or URL.
    #[serde(default)]
    pub query: Option<String>,
    /// When true, return only services that advertise an MCP endpoint.
    #[serde(default)]
    pub mcp_only: Option<bool>,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ServiceArgs {
    /// Service id to inspect (from `dock_servers`).
    pub id: String,
}

#[derive(Debug, Default)]
pub struct CatalogFilter<'a> {
    pub server: Option<&'a str>,
    pub query: Option<&'a str>,
    pub mcp_only: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ServerAppView {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub note: String,
    pub group_id: String,
    pub group_title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tab: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub https_port: Option<u16>,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub https_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcp_url: Option<String>,
    pub status: HealthStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http_status: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latency_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<ExtractedField>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ServerEntry {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub note: String,
    pub addresses: Vec<String>,
    pub services: Vec<ServerAppView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ServersCatalog {
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_host: Option<String>,
    pub checked_at_unix: u64,
    pub summary: Summary,
    pub server_count: usize,
    pub service_count: usize,
    pub servers: Vec<ServerEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ServiceDetail {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub note: String,
    pub group_id: String,
    pub group_title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tab: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
    pub server: String,
    pub server_name: String,
    pub server_addresses: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub https_port: Option<u16>,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub https_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcp_url: Option<String>,
    pub status: HealthStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http_status: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latency_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<ExtractedField>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<ActionView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health_url: Option<String>,
    pub checked_at_unix: u64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<SourceCapture>,
}

fn contains_ci(haystack: &str, needle_lower: &str) -> bool {
    haystack.to_lowercase().contains(needle_lower)
}

fn server_matches(entry: &ServerEntry, needle: &str) -> bool {
    entry.id.eq_ignore_ascii_case(needle)
        || entry.name.eq_ignore_ascii_case(needle)
        || entry
            .addresses
            .iter()
            .any(|addr| addr.eq_ignore_ascii_case(needle))
}

fn app_matches_query(entry: &ServerEntry, app: &ServerAppView, needle_lower: &str) -> bool {
    contains_ci(&app.id, needle_lower)
        || contains_ci(&app.name, needle_lower)
        || contains_ci(&app.note, needle_lower)
        || contains_ci(&app.group_id, needle_lower)
        || contains_ci(&app.group_title, needle_lower)
        || app
            .tab
            .as_deref()
            .is_some_and(|t| contains_ci(t, needle_lower))
        || contains_ci(&app.url, needle_lower)
        || app
            .https_url
            .as_deref()
            .is_some_and(|u| contains_ci(u, needle_lower))
        || app
            .mcp_url
            .as_deref()
            .is_some_and(|u| contains_ci(u, needle_lower))
        || app
            .port
            .is_some_and(|p| p.to_string().contains(needle_lower))
        || contains_ci(&entry.id, needle_lower)
        || contains_ci(&entry.name, needle_lower)
        || entry
            .addresses
            .iter()
            .any(|addr| contains_ci(addr, needle_lower))
}

fn ensure_server_index(
    servers: &mut Vec<ServerEntry>,
    index_by_id: &mut HashMap<String, usize>,
    server_id: &str,
) -> usize {
    if let Some(&idx) = index_by_id.get(server_id) {
        return idx;
    }
    let idx = servers.len();
    let id = server_id.to_owned();
    index_by_id.insert(id.clone(), idx);
    servers.push(ServerEntry {
        id: id.clone(),
        name: id.clone(),
        note: String::new(),
        addresses: vec![id],
        services: Vec::new(),
    });
    idx
}

/// Projects the configured dock and live probe snapshot into a server-grouped catalog.
#[must_use]
pub fn build_servers_catalog(
    config: &Config,
    dock: &DockView,
    filter: &CatalogFilter<'_>,
) -> ServersCatalog {
    let mut servers: Vec<ServerEntry> = config
        .servers
        .iter()
        .map(|spec| ServerEntry {
            id: spec.id.clone(),
            name: spec.name.clone(),
            note: spec.note.clone(),
            addresses: if spec.addresses.is_empty() {
                vec![spec.id.clone()]
            } else {
                spec.addresses.clone()
            },
            services: Vec::new(),
        })
        .collect();
    let mut index_by_id: HashMap<String, usize> = servers
        .iter()
        .enumerate()
        .map(|(i, s)| (s.id.clone(), i))
        .collect();

    let server_filter = filter.server.map(str::trim).filter(|s| !s.is_empty());
    let query_lower = filter
        .query
        .map(str::trim)
        .filter(|q| !q.is_empty())
        .map(str::to_lowercase);

    for group in &dock.groups {
        for svc_view in &group.services {
            let Some(svc_cfg) = config.service(&svc_view.id) else {
                continue;
            };
            let endpoints = config.resolve_endpoints(svc_cfg);
            let server_idx = ensure_server_index(&mut servers, &mut index_by_id, &endpoints.server);

            if filter.mcp_only && endpoints.mcp_url.is_none() {
                continue;
            }
            if let Some(target) = server_filter
                && !server_matches(&servers[server_idx], target)
            {
                continue;
            }

            let app = ServerAppView {
                id: svc_view.id.clone(),
                name: svc_view.name.clone(),
                note: svc_view.note.clone(),
                group_id: group.id.clone(),
                group_title: group.title.clone(),
                tab: group.tab.clone(),
                zone: group.zone.clone(),
                port: endpoints.port,
                https_port: endpoints.https_port,
                url: endpoints.url,
                https_url: endpoints.https_url,
                mcp_url: endpoints.mcp_url,
                status: svc_view.status,
                http_status: svc_view.http_status,
                latency_ms: svc_view.latency_ms,
                error: svc_view.error.clone(),
                fields: svc_view.fields.clone(),
            };

            if let Some(needle) = &query_lower
                && !app_matches_query(&servers[server_idx], &app, needle)
            {
                continue;
            }
            servers[server_idx].services.push(app);
        }
    }

    let drop_empty = query_lower.is_some() || filter.mcp_only;
    servers.retain(|entry| {
        if let Some(target) = server_filter
            && !server_matches(entry, target)
        {
            return false;
        }
        !(drop_empty && entry.services.is_empty())
    });

    let service_count = servers.iter().map(|s| s.services.len()).sum();
    ServersCatalog {
        title: dock.title.clone(),
        default_host: config.default_host.clone(),
        checked_at_unix: dock.checked_at_unix,
        summary: dock.summary,
        server_count: servers.len(),
        service_count,
        servers,
    }
}

/// Projects one service's config and live probe data into an MCP detail response.
#[must_use]
pub fn build_service_detail(config: &Config, data: ServiceDataView) -> Option<ServiceDetail> {
    let (group, svc_cfg) = config.groups.iter().find_map(|group| {
        group
            .services
            .iter()
            .find(|svc| svc.id == data.service.id)
            .map(|svc| (group, svc))
    })?;
    let endpoints = config.resolve_endpoints(svc_cfg);
    let server_name = config
        .server_spec(&endpoints.server)
        .map_or_else(|| endpoints.server.clone(), |s| s.name.clone());
    let server_addresses = config.server_addresses(&endpoints.server);

    Some(ServiceDetail {
        id: data.service.id,
        name: data.service.name,
        note: data.service.note,
        group_id: group.id.clone(),
        group_title: group.title.clone(),
        tab: group.tab.clone(),
        zone: group.zone.clone(),
        server: endpoints.server,
        server_name,
        server_addresses,
        port: endpoints.port,
        https_port: endpoints.https_port,
        url: endpoints.url,
        https_url: endpoints.https_url,
        mcp_url: endpoints.mcp_url,
        status: data.service.status,
        http_status: data.service.http_status,
        latency_ms: data.service.latency_ms,
        error: data.service.error,
        fields: data.service.fields,
        actions: data.service.actions,
        health_url: data.health_url,
        checked_at_unix: data.checked_at_unix,
        sources: data.sources,
    })
}

fn to_value(value: impl Serialize) -> Value {
    serde_json::to_value(value).expect("MCP responses serialize to JSON")
}

fn error_result(code: &str, message: impl Into<String>) -> CallToolResult {
    let mut result = CallToolResult::structured(json!({
        "error": message.into(),
        "code": code,
    }));
    result.is_error = Some(true);
    result
}

#[derive(Clone)]
struct Tools {
    state: Arc<DockState>,
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl Tools {
    fn new(state: Arc<DockState>) -> Self {
        Self {
            state,
            tool_router: Self::tool_router(),
        }
    }

    #[tool(
        description = "List every server (host) and the server applications running on it, including host addresses, ports, HTTP/HTTPS URLs, MCP endpoint URLs, notes, and current health status. Optional filters: server, query, mcp_only."
    )]
    async fn dock_servers(&self, Parameters(args): Parameters<ServersArgs>) -> CallToolResult {
        let dock = self.state.dock_view().await;
        let catalog = build_servers_catalog(
            self.state.config(),
            &dock,
            &CatalogFilter {
                server: args.server.as_deref(),
                query: args.query.as_deref(),
                mcp_only: args.mcp_only.unwrap_or(false),
            },
        );
        CallToolResult::structured(to_value(catalog))
    }

    #[tool(
        description = "Read detailed information for one service by id, including server host/addresses, HTTP/HTTPS and MCP URLs, health status, extracted metrics, available actions, and raw captured probe payloads."
    )]
    async fn dock_service(&self, Parameters(args): Parameters<ServiceArgs>) -> CallToolResult {
        let Some(data) = self.state.service_data(&args.id).await else {
            return error_result("not_found", format!("service not found: {}", args.id));
        };
        let Some(detail) = build_service_detail(self.state.config(), data) else {
            return error_result("not_found", format!("service not found: {}", args.id));
        };
        CallToolResult::structured(to_value(detail))
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for Tools {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                env!("CARGO_PKG_NAME"),
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions(INSTRUCTIONS)
    }
}

/// Mounts the stateless Streamable HTTP MCP service at `/mcp`.
pub fn endpoint<S: Clone + Send + Sync + 'static>(state: Arc<DockState>) -> Router<S> {
    let tools = Tools::new(state);
    let service = StreamableHttpService::new(
        move || Ok(tools.clone()),
        Arc::new(NeverSessionManager::default()),
        StreamableHttpServerConfig::default()
            .disable_allowed_hosts()
            .with_legacy_session_mode(false),
    );
    Router::new().nest_service("/mcp", service)
}
