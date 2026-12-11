pub mod config;
pub mod mcp;
pub mod probe;

use crate::probe::DockState;
use axum::{
    Json, Router,
    extract::{Path as UrlPath, State},
    http::{StatusCode, Uri, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Serialize;
use std::sync::Arc;
use tower_http::trace::TraceLayer;

static UI: include_dir::Dir<'_> = include_dir::include_dir!("$CARGO_MANIFEST_DIR/client/dist");

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    version: &'static str,
}

pub fn app(state: Arc<DockState>) -> Router {
    let api = Router::new()
        .route("/health", get(api_health))
        .route("/dock", get(api_dock))
        .route("/refresh", post(api_refresh))
        .route("/services/{id}/data", get(api_service_data))
        .route(
            "/services/{id}/actions/{action_id}",
            post(api_service_action),
        )
        .fallback(api_not_found);

    Router::new()
        .route("/healthz", get(healthz))
        .route("/api", axum::routing::any(api_not_found))
        .route("/api/", axum::routing::any(api_not_found))
        .nest("/api", api)
        .merge(mcp::endpoint(Arc::clone(&state)))
        .fallback_service(get(ui))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

async fn ui(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    let file = UI.get_file(path).unwrap_or_else(|| {
        UI.get_file("index.html")
            .expect("build requires index.html")
    });
    let content_type = mime_guess::from_path(file.path()).first_or_octet_stream();
    (
        [(header::CONTENT_TYPE, content_type.as_ref())],
        file.contents(),
    )
        .into_response()
}

async fn healthz() -> &'static str {
    "ok\n"
}

async fn api_health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
    })
}

async fn api_dock(State(state): State<Arc<DockState>>) -> Response {
    Json(state.dock_view().await).into_response()
}

async fn api_refresh(State(state): State<Arc<DockState>>) -> Response {
    Json(state.refresh_all().await).into_response()
}

async fn api_service_data(
    State(state): State<Arc<DockState>>,
    UrlPath(id): UrlPath<String>,
) -> Response {
    match state.service_data(&id).await {
        Some(data) => Json(data).into_response(),
        None => (StatusCode::NOT_FOUND, "service not found\n").into_response(),
    }
}

async fn api_service_action(
    State(state): State<Arc<DockState>>,
    UrlPath((id, action_id)): UrlPath<(String, String)>,
) -> Response {
    match state.run_action(&id, &action_id).await {
        Some(result) => Json(result).into_response(),
        None => (StatusCode::NOT_FOUND, "service or action not found\n").into_response(),
    }
}

async fn api_not_found() -> impl IntoResponse {
    (StatusCode::NOT_FOUND, "API route not found\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::Request,
        routing::post as route_post,
    };
    use serde_json::{Value, json};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::net::TcpListener;
    use tower::ServiceExt;

    fn sample_state(yaml: &str) -> Arc<DockState> {
        Arc::new(DockState::new(config::parse(yaml).expect("valid config")))
    }

    async fn get_uri(router: Router, uri: &str) -> Response {
        router
            .oneshot(
                Request::builder()
                    .uri(uri)
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response")
    }

    async fn start_mock_upstream(
        action_hits: Arc<AtomicUsize>,
    ) -> (u16, tokio::task::JoinHandle<()>) {
        let mock = Router::new()
            .route(
                "/health",
                get(|| async { Json(json!({"status": "ok", "version": "1.2.3"})) }),
            )
            .route(
                "/stats",
                get(|| async {
                    Json(json!({
                        "making": 1,
                        "queued": 2,
                        "ram_free": 32_212_254_720_u64
                    }))
                }),
            )
            .route(
                "/free",
                route_post(move || {
                    let hits = action_hits.clone();
                    async move {
                        hits.fetch_add(1, Ordering::SeqCst);
                        Json(json!({"freed": true}))
                    }
                }),
            )
            .route("/broken", get(|| async { StatusCode::SERVICE_UNAVAILABLE }));
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let port = listener.local_addr().expect("addr").port();
        let handle = tokio::spawn(async move {
            let _ = axum::serve(listener, mock).await;
        });
        (port, handle)
    }

    async fn json_body(response: Response) -> Value {
        serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("bytes"),
        )
        .expect("json")
    }

    fn assert_extended_metadata(dock: &Value) {
        assert_eq!(dock["groups"][0]["kind"], "studio", "group kind serialized");
        assert_eq!(dock["groups"][0]["tab"], "home", "group tab serialized");
        assert_eq!(dock["groups"][0]["zone"], "main", "group zone serialized");
        assert_eq!(dock["groups"][0]["tone"], "teal", "group tone serialized");
        assert_eq!(dock["groups"][0]["badge"], "MAIN", "group badge serialized");
        let svc0 = &dock["groups"][0]["services"][0];
        assert_eq!(svc0["pinned"], true, "service pinned serialized");
        assert_eq!(svc0["tone"], "teal", "service tone serialized");
        assert_eq!(svc0["badge"], "v1", "service badge serialized");
        assert_eq!(
            svc0["icon_url"], "https://example.com/icon.svg",
            "service icon_url serialized"
        );
    }

    fn sample_probe_yaml(port: u16) -> String {
        format!(
            r"
title: Test Dock
groups:
  - id: main
    title: Main
    kind: studio
    tab: home
    zone: main
    tone: teal
    badge: MAIN
    services:
      - id: svc-ok
        name: Healthy Service
        pinned: true
        tone: teal
        badge: v1
        icon_url: https://example.com/icon.svg
        link: {{ port: {port} }}
        health:
          url: http://127.0.0.1:{port}/health
          fields:
            - label: Ver
              pointer: /version
        metrics:
          - name: stats
            url: http://127.0.0.1:{port}/stats
            fields:
              - label: 生成中
                pointer: /making
              - label: RAM空き
                pointer: /ram_free
                format: bytes_gb
        actions:
          - id: free
            label: メモリ解放
            method: POST
            url: http://127.0.0.1:{port}/free
      - id: svc-bad
        name: Broken Service
        link: {{ port: {port} }}
        health:
          url: http://127.0.0.1:{port}/broken
      - id: svc-down
        name: Down Service
        link: {{ port: 9 }}
        health:
          url: http://127.0.0.1:1/nope
"
        )
    }

    #[tokio::test]
    async fn probes_live_endpoints_extracts_metrics_and_runs_actions() {
        let action_hits = Arc::new(AtomicUsize::new(0));
        let (port, server) = start_mock_upstream(action_hits.clone()).await;
        let yaml = sample_probe_yaml(port);

        let router = app(sample_state(&yaml));
        let resp = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/refresh")
                    .body(Body::empty())
                    .expect("req"),
            )
            .await
            .expect("resp");
        assert_eq!(resp.status(), StatusCode::OK, "refresh succeeds");
        let dock = json_body(resp).await;
        assert_eq!(dock["summary"]["ok"], 1, "one ok service");
        assert_eq!(dock["summary"]["degraded"], 1, "one degraded service");
        assert_eq!(dock["summary"]["down"], 1, "one down service");
        assert_extended_metadata(&dock);
        let fields = dock["groups"][0]["services"][0]["fields"]
            .as_array()
            .expect("fields");
        assert_eq!(fields[0]["value"], "1.2.3", "health version field");
        assert_eq!(fields[1]["value"], "1", "metric making field");
        assert_eq!(fields[2]["value"], "30.0 GB", "metric bytes_gb field");

        let data_resp = get_uri(router.clone(), "/api/services/svc-ok/data").await;
        assert_eq!(data_resp.status(), StatusCode::OK, "service data ok");
        let data = json_body(data_resp).await;
        assert_eq!(
            data["sources"].as_array().expect("sources").len(),
            2,
            "captures health and stats raw payloads"
        );
        assert_eq!(
            data["sources"][1]["json"]["queued"], 2,
            "raw JSON preserved for inspector"
        );

        let act_resp = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/services/svc-ok/actions/free")
                    .body(Body::empty())
                    .expect("req"),
            )
            .await
            .expect("resp");
        assert_eq!(act_resp.status(), StatusCode::OK, "action returns 200");
        let act = json_body(act_resp).await;
        assert_eq!(act["ok"], true, "action succeeded");
        assert_eq!(action_hits.load(Ordering::SeqCst), 1, "mock received POST");

        let missing = get_uri(router, "/api/services/unknown/data").await;
        assert_eq!(
            missing.status(),
            StatusCode::NOT_FOUND,
            "unknown service 404"
        );

        server.abort();
    }

    #[tokio::test]
    async fn healthz_and_spa_and_api_fallback_behave_consistently() {
        let state = sample_state(
            "groups: [{id: g, title: G, services: [{id: a, name: A, link: {port: 80}}]}]",
        );
        let router = app(state);

        let healthz = get_uri(router.clone(), "/healthz").await;
        assert_eq!(healthz.status(), StatusCode::OK, "healthz ok");
        assert_eq!(
            to_bytes(healthz.into_body(), usize::MAX).await.expect("b"),
            "ok\n",
            "healthz body"
        );

        let api_h = get_uri(router.clone(), "/api/health").await;
        assert_eq!(api_h.status(), StatusCode::OK, "api health ok");

        for missing in ["/api", "/api/", "/api/nope"] {
            let r = get_uri(router.clone(), missing).await;
            assert_eq!(r.status(), StatusCode::NOT_FOUND, "{missing} is 404");
        }

        let spa = get_uri(router, "/services/a").await;
        assert_eq!(spa.status(), StatusCode::OK, "client route serves SPA");
        assert_eq!(
            spa.headers().get("content-type").expect("ct"),
            "text/html",
            "html content type"
        );
    }

    async fn mcp_rpc(router: &Router, message: Value) -> Value {
        let response = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/mcp")
                    .header("host", "dock.example.local")
                    .header("content-type", "application/json")
                    .header("accept", "application/json, text/event-stream")
                    .body(Body::from(message.to_string()))
                    .expect("mcp request"),
            )
            .await
            .expect("mcp response");
        assert!(
            response.status().is_success(),
            "mcp status: {}",
            response.status()
        );
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("mcp body");
        let text = String::from_utf8(bytes.to_vec()).expect("utf8 mcp body");
        text.lines()
            .rev()
            .find_map(|line| {
                line.strip_prefix("data: ")
                    .and_then(|raw| serde_json::from_str::<Value>(raw).ok())
            })
            .or_else(|| serde_json::from_str(&text).ok())
            .expect("json-rpc payload")
    }

    async fn mcp_call(router: &Router, name: &str, arguments: Value) -> Value {
        let reply = mcp_rpc(
            router,
            json!({
                "jsonrpc": "2.0",
                "id": 9,
                "method": "tools/call",
                "params": { "name": name, "arguments": arguments }
            }),
        )
        .await;
        reply["result"].clone()
    }

    const MCP_SAMPLE_YAML: &str = r"
title: Home Dock
default_host: node-a
servers:
  - id: node-a
    name: node-a
    note: Primary host
    addresses: [node-a, 192.0.2.10]
  - id: worker-b
    note: GPU worker
    addresses: [worker-b]
  - id: edge-vps
    name: edge-vps (VPS)
    addresses: [edge-vps]
groups:
  - id: studio-main
    title: Studio
    kind: studio
    zone: main
    services:
      - id: video-desk
        name: Video Desk
        note: Video generator
        mcp: /mcp
        link: { host: worker-b, port: 5018 }
  - id: daily
    title: Daily
    services:
      - id: reader
        name: Reader
        server: edge-vps
        link: { href: https://reader.example.com/ }
  - id: system-monitor
    title: System Monitor
    kind: monitor
    services:
      - id: task-server
        name: Task Server
        note: Markdown task MCP server
        mcp: /mcp
        link: { port: 5005 }
      - id: version-server
        name: Version Server
        note: Release hub
        link: { port: 5007 }
";

    #[tokio::test]
    async fn mcp_lists_servers_filters_apps_and_inspects_service() {
        let router = app(sample_state(MCP_SAMPLE_YAML));

        let init = mcp_rpc(
            &router,
            json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": {
                    "protocolVersion": "2025-03-26",
                    "capabilities": {},
                    "clientInfo": { "name": "test", "version": "1" }
                }
            }),
        )
        .await;
        assert!(
            init["result"]["capabilities"]["tools"].is_object(),
            "initialize advertises tools: {init}"
        );
        assert!(
            init["result"]["instructions"]
                .as_str()
                .expect("instructions")
                .contains("dock_servers"),
            "instructions guide caller to dock_servers: {init}"
        );

        let listed = mcp_rpc(
            &router,
            json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {} }),
        )
        .await;
        let mut tool_names: Vec<&str> = listed["result"]["tools"]
            .as_array()
            .expect("tools array")
            .iter()
            .map(|t| t["name"].as_str().expect("tool name"))
            .collect();
        tool_names.sort_unstable();
        assert_eq!(
            tool_names,
            ["dock_servers", "dock_service"],
            "advertises dock_servers and dock_service"
        );

        let all = mcp_call(&router, "dock_servers", json!({})).await;
        let sc = &all["structuredContent"];
        assert_eq!(sc["server_count"], 3, "three servers listed");
        assert_eq!(sc["service_count"], 4, "four services listed");
        assert_eq!(sc["servers"][0]["id"], "node-a", "node-a first");
        assert_eq!(
            sc["servers"][0]["addresses"],
            json!(["node-a", "192.0.2.10"]),
            "node-a addresses included"
        );
        assert_eq!(
            sc["servers"][0]["services"][0]["mcp_url"], "http://node-a:5005/mcp",
            "task-server mcp url resolved"
        );

        let by_query = mcp_call(&router, "dock_servers", json!({ "query": "task-server" })).await;
        let qsc = &by_query["structuredContent"];
        assert_eq!(qsc["server_count"], 1, "only matching server returned");
        assert_eq!(qsc["service_count"], 1, "only task-server matched");
        assert_eq!(qsc["servers"][0]["services"][0]["id"], "task-server");

        let by_ip = mcp_call(&router, "dock_servers", json!({ "server": "192.0.2.10" })).await;
        assert_eq!(
            by_ip["structuredContent"]["servers"][0]["id"], "node-a",
            "server filter matches by address"
        );
        assert_eq!(
            by_ip["structuredContent"]["service_count"], 2,
            "node-a has task-server and version-server"
        );

        let mcp_only = mcp_call(&router, "dock_servers", json!({ "mcp_only": true })).await;
        let msc = &mcp_only["structuredContent"];
        assert_eq!(msc["server_count"], 2, "node-a and worker-b have mcp");
        assert_eq!(msc["service_count"], 2, "task-server and video-desk");

        let detail = mcp_call(&router, "dock_service", json!({ "id": "task-server" })).await;
        let dsc = &detail["structuredContent"];
        assert_eq!(dsc["server"], "node-a", "detail server id");
        assert_eq!(
            dsc["server_addresses"],
            json!(["node-a", "192.0.2.10"]),
            "detail server addresses"
        );
        assert_eq!(dsc["mcp_url"], "http://node-a:5005/mcp", "detail mcp_url");

        let missing = mcp_call(&router, "dock_service", json!({ "id": "nope" })).await;
        assert_eq!(missing["isError"], true, "missing service returns isError");
        assert_eq!(
            missing["structuredContent"]["code"], "not_found",
            "missing service error code"
        );
    }

    #[tokio::test]
    async fn mcp_synthesizes_servers_for_legacy_yaml_without_servers_section() {
        let yaml = r"
groups:
  - id: core
    title: Core
    services:
      - id: local-app
        name: Local App
        link: { port: 5000 }
      - id: remote-app
        name: Remote App
        link: { host: worker-b, port: 5018 }
";
        let router = app(sample_state(yaml));
        let all = mcp_call(&router, "dock_servers", json!({})).await;
        let sc = &all["structuredContent"];
        assert_eq!(sc["server_count"], 2, "synthesized local and worker-b");
        assert_eq!(sc["servers"][0]["id"], "local", "default server is local");
        assert_eq!(
            sc["servers"][1]["id"], "worker-b",
            "remote host synthesized"
        );
    }

    #[tokio::test]
    async fn api_dock_and_mcp_preserve_dev_tab_metadata() {
        let yaml = r"
title: Home Dock
default_host: node-a
groups:
  - id: dev-agents
    title: 開発・エージェント
    tab: dev
    services:
      - id: agent-talk
        name: Agent Talk
        note: エージェント対話
        link: { port: 5002 }
";
        let router = app(sample_state(yaml));
        let dock_resp = get_uri(router.clone(), "/api/dock").await;
        assert_eq!(dock_resp.status(), StatusCode::OK, "api dock ok");
        let dock = json_body(dock_resp).await;
        assert_eq!(dock["groups"][0]["tab"], "dev", "api dock exposes tab: dev");

        let listed = mcp_call(&router, "dock_servers", json!({ "query": "dev" })).await;
        let lsc = &listed["structuredContent"];
        assert_eq!(lsc["service_count"], 1, "mcp query matches dev tab");
        assert_eq!(
            lsc["servers"][0]["services"][0]["tab"], "dev",
            "mcp dock_servers exposes tab"
        );

        let detail = mcp_call(&router, "dock_service", json!({ "id": "agent-talk" })).await;
        assert_eq!(
            detail["structuredContent"]["tab"], "dev",
            "mcp dock_service exposes tab"
        );
    }
}
