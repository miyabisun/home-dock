//! Background health probing, metric extraction, raw payload capture, and whitelisted actions.
use crate::config::{
    ActionMethod, Config, ExtractedField, GroupKind, Link, ServerSpec, Service, Tone, extract_field,
};
use serde::Serialize;
use serde_json::Value;
use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::sync::{RwLock, Semaphore};

/// Maximum raw response bytes kept per endpoint for the detail inspector.
const MAX_RAW_BYTES: usize = 64 * 1024;
/// Maximum concurrent probes per refresh cycle.
const MAX_CONCURRENT_PROBES: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthStatus {
    Ok,
    Degraded,
    Down,
    Unmonitored,
    Pending,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ActionView {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ServiceView {
    pub id: String,
    pub name: String,
    pub note: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcp: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    pub pinned: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tone: Option<Tone>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub badge: Option<String>,
    pub link: Link,
    pub status: HealthStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http_status: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latency_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub fields: Vec<ExtractedField>,
    pub actions: Vec<ActionView>,
    pub has_data: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GroupView {
    pub id: String,
    pub title: String,
    pub kind: GroupKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tab: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tone: Option<Tone>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub badge: Option<String>,
    pub services: Vec<ServiceView>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Summary {
    pub total: usize,
    pub monitored: usize,
    pub ok: usize,
    pub degraded: usize,
    pub down: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DockView {
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_host: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub servers: Vec<ServerSpec>,
    pub checked_at_unix: u64,
    pub summary: Summary,
    pub groups: Vec<GroupView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SourceCapture {
    pub name: String,
    pub url: String,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http_status: Option<u16>,
    pub latency_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub json: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ServiceDataView {
    pub service: ServiceView,
    pub checked_at_unix: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health_url: Option<String>,
    pub sources: Vec<SourceCapture>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ActionResult {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http_status: Option<u16>,
    pub message: String,
    pub service: ServiceView,
}

#[derive(Debug, Clone)]
struct ProbeEntry {
    view: ServiceView,
    sources: Vec<SourceCapture>,
    checked_at_unix: u64,
}

#[derive(Debug, Default)]
struct Snapshot {
    checked_at_unix: u64,
    entries: HashMap<String, ProbeEntry>,
}

pub struct DockState {
    config: Config,
    http: reqwest::Client,
    snapshot: RwLock<Snapshot>,
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn actions_view(service: &Service) -> Vec<ActionView> {
    service
        .actions
        .iter()
        .map(|a| ActionView {
            id: a.id.clone(),
            label: a.label.clone(),
        })
        .collect()
}

fn initial_service_view(service: &Service) -> ServiceView {
    let monitored = service.health.is_some();
    ServiceView {
        id: service.id.clone(),
        name: service.name.clone(),
        note: service.note.clone(),
        server: service.server.clone(),
        mcp: service.mcp.clone(),
        icon: service.icon.clone(),
        icon_url: service.icon_url.clone(),
        pinned: service.pinned,
        tone: service.tone,
        badge: service.badge.clone(),
        link: service.link.clone(),
        status: if monitored {
            HealthStatus::Pending
        } else {
            HealthStatus::Unmonitored
        },
        http_status: None,
        latency_ms: None,
        error: None,
        fields: Vec::new(),
        actions: actions_view(service),
        has_data: monitored || !service.metrics.is_empty(),
    }
}

/// Computes aggregate health counts over all service views.
#[must_use]
pub fn summarize(groups: &[GroupView]) -> Summary {
    let mut summary = Summary {
        total: 0,
        monitored: 0,
        ok: 0,
        degraded: 0,
        down: 0,
    };
    for service in groups.iter().flat_map(|g| &g.services) {
        summary.total += 1;
        match service.status {
            HealthStatus::Ok => {
                summary.monitored += 1;
                summary.ok += 1;
            }
            HealthStatus::Degraded => {
                summary.monitored += 1;
                summary.degraded += 1;
            }
            HealthStatus::Down => {
                summary.monitored += 1;
                summary.down += 1;
            }
            HealthStatus::Pending => {
                summary.monitored += 1;
            }
            HealthStatus::Unmonitored => {}
        }
    }
    summary
}

#[derive(Clone)]
struct Fetched {
    http_status: Option<u16>,
    latency_ms: u64,
    error: Option<String>,
    json: Option<Value>,
    text: Option<String>,
}

async fn fetch_url(client: &reqwest::Client, url: &str) -> Fetched {
    let started = Instant::now();
    let elapsed_ms = || u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    let response = match client.get(url).send().await {
        Ok(res) => res,
        Err(err) => {
            return Fetched {
                http_status: None,
                latency_ms: elapsed_ms(),
                error: Some(if err.is_timeout() {
                    "タイムアウト".into()
                } else {
                    "接続できません".into()
                }),
                json: None,
                text: None,
            };
        }
    };
    let status = response.status().as_u16();
    let Ok(bytes) = response.bytes().await else {
        return Fetched {
            http_status: Some(status),
            latency_ms: elapsed_ms(),
            error: Some("応答の読み込みに失敗".into()),
            json: None,
            text: None,
        };
    };
    let latency_ms = elapsed_ms();
    let slice = &bytes[..bytes.len().min(MAX_RAW_BYTES)];
    let (json, text) = if let Ok(parsed) = serde_json::from_slice::<Value>(slice) {
        (Some(parsed), None)
    } else {
        let preview = String::from_utf8_lossy(slice)
            .chars()
            .take(512)
            .collect::<String>();
        let text = if preview.trim().is_empty() {
            None
        } else {
            Some(preview)
        };
        (None, text)
    };
    let error = if (200..300).contains(&status) {
        None
    } else {
        Some(format!("HTTP {status}"))
    };
    Fetched {
        http_status: Some(status),
        latency_ms,
        error,
        json,
        text,
    }
}

async fn probe_one(client: &reqwest::Client, service: &Service) -> ProbeEntry {
    let mut cache: HashMap<String, Fetched> = HashMap::new();
    let mut fields = Vec::new();
    let mut sources = Vec::new();

    let (status, http_status, latency_ms, error) = if let Some(health) = &service.health {
        let fetched = fetch_url(client, &health.url).await;
        if let Some(json) = &fetched.json {
            for spec in &health.fields {
                if let Some(extracted) = extract_field(json, spec) {
                    fields.push(extracted);
                }
            }
        }
        let status = match fetched.http_status {
            Some(code) if (200..300).contains(&code) => HealthStatus::Ok,
            Some(_) => HealthStatus::Degraded,
            None => HealthStatus::Down,
        };
        let has_matching_metric = service.metrics.iter().any(|m| m.url == health.url);
        if !has_matching_metric {
            sources.push(SourceCapture {
                name: "health".into(),
                url: health.url.clone(),
                ok: status == HealthStatus::Ok,
                http_status: fetched.http_status,
                latency_ms: fetched.latency_ms,
                error: fetched.error.clone(),
                json: fetched.json.clone(),
                text: fetched.text.clone(),
            });
        }
        let result = (
            status,
            fetched.http_status,
            Some(fetched.latency_ms),
            fetched.error.clone(),
        );
        cache.insert(health.url.clone(), fetched);
        result
    } else {
        (HealthStatus::Unmonitored, None, None, None)
    };

    for metric in &service.metrics {
        let fetched = if let Some(existing) = cache.get(&metric.url) {
            existing.clone()
        } else {
            let f = fetch_url(client, &metric.url).await;
            cache.insert(metric.url.clone(), f.clone());
            f
        };
        if let Some(json) = &fetched.json {
            for spec in &metric.fields {
                if let Some(extracted) = extract_field(json, spec) {
                    fields.push(extracted);
                }
            }
        }
        sources.push(SourceCapture {
            name: metric.name.clone(),
            url: metric.url.clone(),
            ok: fetched.http_status.is_some_and(|c| (200..300).contains(&c)),
            http_status: fetched.http_status,
            latency_ms: fetched.latency_ms,
            error: fetched.error,
            json: fetched.json,
            text: fetched.text,
        });
    }

    let checked_at_unix = now_unix();
    let view = ServiceView {
        id: service.id.clone(),
        name: service.name.clone(),
        note: service.note.clone(),
        server: service.server.clone(),
        mcp: service.mcp.clone(),
        icon: service.icon.clone(),
        icon_url: service.icon_url.clone(),
        pinned: service.pinned,
        tone: service.tone,
        badge: service.badge.clone(),
        link: service.link.clone(),
        status,
        http_status,
        latency_ms,
        error,
        fields,
        actions: actions_view(service),
        has_data: !sources.is_empty(),
    };
    ProbeEntry {
        view,
        sources,
        checked_at_unix,
    }
}

impl DockState {
    /// Creates a new dock state for `config`.
    ///
    /// # Panics
    /// Panics if the underlying TLS HTTP client fails to initialize.
    #[must_use]
    pub fn new(config: Config) -> Self {
        let timeout = Duration::from_millis(config.timeout_ms);
        let http = reqwest::Client::builder()
            .connect_timeout(timeout)
            .timeout(timeout)
            .build()
            .expect("HTTP client always builds");
        Self {
            config,
            http,
            snapshot: RwLock::new(Snapshot::default()),
        }
    }

    #[must_use]
    pub fn config(&self) -> &Config {
        &self.config
    }

    #[must_use]
    pub fn poll_interval(&self) -> Duration {
        Duration::from_secs(self.config.poll_seconds)
    }

    /// Probes every configured service concurrently and updates the cached snapshot.
    pub async fn refresh_all(self: &Arc<Self>) -> DockView {
        let services: Vec<Service> = self
            .config
            .groups
            .iter()
            .flat_map(|g| g.services.iter().cloned())
            .collect();
        let sem = Arc::new(Semaphore::new(MAX_CONCURRENT_PROBES));
        let mut handles = Vec::with_capacity(services.len());
        for service in services {
            let client = self.http.clone();
            let permit_sem = sem.clone();
            handles.push(tokio::spawn(async move {
                let _permit = permit_sem.acquire_owned().await;
                let id = service.id.clone();
                let entry = probe_one(&client, &service).await;
                (id, entry)
            }));
        }
        let mut entries = HashMap::with_capacity(handles.len());
        for handle in handles {
            if let Ok((id, entry)) = handle.await {
                entries.insert(id, entry);
            }
        }
        let checked_at_unix = now_unix();
        {
            let mut guard = self.snapshot.write().await;
            guard.checked_at_unix = checked_at_unix;
            guard.entries = entries;
        }
        self.dock_view().await
    }

    pub async fn dock_view(&self) -> DockView {
        let guard = self.snapshot.read().await;
        let groups: Vec<GroupView> = self
            .config
            .groups
            .iter()
            .map(|group| GroupView {
                id: group.id.clone(),
                title: group.title.clone(),
                kind: group.kind,
                tab: group.tab.clone(),
                zone: group.zone.clone(),
                tone: group.tone,
                badge: group.badge.clone(),
                services: group
                    .services
                    .iter()
                    .map(|service| {
                        guard
                            .entries
                            .get(&service.id)
                            .map_or_else(|| initial_service_view(service), |e| e.view.clone())
                    })
                    .collect(),
            })
            .collect();
        let summary = summarize(&groups);
        DockView {
            title: self.config.title.clone(),
            default_host: self.config.default_host.clone(),
            servers: self.config.servers.clone(),
            checked_at_unix: guard.checked_at_unix,
            summary,
            groups,
        }
    }

    pub async fn service_data(&self, id: &str) -> Option<ServiceDataView> {
        let service = self.config.service(id)?;
        let guard = self.snapshot.read().await;
        let (view, sources, checked_at_unix) = match guard.entries.get(id) {
            Some(entry) => (
                entry.view.clone(),
                entry.sources.clone(),
                entry.checked_at_unix,
            ),
            None => (initial_service_view(service), Vec::new(), 0),
        };
        Some(ServiceDataView {
            service: view,
            checked_at_unix,
            health_url: service.health.as_ref().map(|h| h.url.clone()),
            sources,
        })
    }

    /// Executes a whitelisted action declared in `dock.yaml`, then re-probes that service.
    ///
    /// # Errors
    /// Returns `None` when the service or action ID does not exist.
    pub async fn run_action(&self, service_id: &str, action_id: &str) -> Option<ActionResult> {
        let service = self.config.service(service_id)?.clone();
        let action = service.actions.iter().find(|a| a.id == action_id)?.clone();
        let method = match action.method {
            ActionMethod::Post => reqwest::Method::POST,
            ActionMethod::Put => reqwest::Method::PUT,
            ActionMethod::Delete => reqwest::Method::DELETE,
        };
        let mut req = self.http.request(method, &action.url);
        if let Some(body) = &action.json {
            req = req.json(body);
        }
        let (ok, http_status, message) = match req.send().await {
            Ok(resp) => {
                let code = resp.status().as_u16();
                let success = resp.status().is_success();
                let message = if success {
                    format!("{} を実行しました (HTTP {code})", action.label)
                } else {
                    format!("{} が失敗しました (HTTP {code})", action.label)
                };
                (success, Some(code), message)
            }
            Err(err) => (
                false,
                None,
                format!("{} の送信に失敗しました: {err}", action.label),
            ),
        };

        let entry = probe_one(&self.http, &service).await;
        let view = entry.view.clone();
        {
            let mut guard = self.snapshot.write().await;
            guard.entries.insert(service.id.clone(), entry);
        }
        Some(ActionResult {
            ok,
            http_status,
            message,
            service: view,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarizes_monitored_and_unmonitored_services() {
        let mk = |id: &str, status: HealthStatus| ServiceView {
            id: id.into(),
            name: id.into(),
            note: String::new(),
            server: None,
            mcp: None,
            icon: None,
            icon_url: None,
            pinned: false,
            tone: None,
            badge: None,
            link: Link {
                href: None,
                host: None,
                port: Some(80),
                https_port: None,
            },
            status,
            http_status: None,
            latency_ms: None,
            error: None,
            fields: Vec::new(),
            actions: Vec::new(),
            has_data: false,
        };
        let groups = vec![GroupView {
            id: "g".into(),
            title: "G".into(),
            kind: GroupKind::Apps,
            tab: None,
            zone: None,
            tone: None,
            badge: None,
            services: vec![
                mk("a", HealthStatus::Ok),
                mk("b", HealthStatus::Ok),
                mk("c", HealthStatus::Degraded),
                mk("d", HealthStatus::Down),
                mk("e", HealthStatus::Unmonitored),
            ],
        }];
        assert_eq!(
            summarize(&groups),
            Summary {
                total: 5,
                monitored: 4,
                ok: 2,
                degraded: 1,
                down: 1,
            },
            "counts every status bucket accurately"
        );
    }
}
