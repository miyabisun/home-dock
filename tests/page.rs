//! Real-browser verification of Home Dock in `chrome-headless-shell` over CDP.
//!
//! One browser and one server: tests run in parallel (up to four concurrent `BrowserContext`s
//! inside that single browser), each on an isolated page in a 1280x720 dark window. Set
//! `CHROME_CDP_URL=ws://...` to reuse an already running `chrome-headless-shell`.
#![allow(clippy::unwrap_used)]
use serde_json::{Value, json};
use std::{future::Future, pin::Pin, sync::Arc, time::Instant};
use tokio::sync::Semaphore;

use browser::{Browser, Page};
use server::Server;

#[path = "support/browser.rs"]
mod browser;
#[path = "support/cdp.rs"]
mod cdp;
#[path = "support/server.rs"]
mod server;

/// Maximum number of concurrent `BrowserContext`s sharing the single browser process.
const CONCURRENCY: usize = 4;

type Run = Pin<Box<dyn Future<Output = ()> + Send>>;
type Test = (&'static str, fn(Arc<Page>, Arc<Server>) -> Run);

macro_rules! test {
    ($title:literal, $test:ident) => {
        ($title, |page, server| Box::pin($test(page, server)))
    };
}

const TESTS: &[Test] = &[
    test!(
        "dock cards flow without horizontal overflow across viewports and themes",
        dock_flows_across_viewports_and_themes
    ),
    test!(
        "long service names stay within 320px and keyboard focus reaches links",
        long_name_and_keyboard
    ),
    test!(
        "detail view renders metrics and raw json without page overflow",
        detail_renders_data_without_overflow
    ),
    test!(
        "structured mobile home fits one screen and separates zones and monitor tab",
        structured_home_fits_mobile_and_separates_zones_and_monitor
    ),
    test!(
        "home tab bundles render in order below studios without overflow",
        home_tab_bundles_render_in_order_without_overflow
    ),
    test!(
        "dev tab isolates services, supports empty state, and fits mobile and desktop",
        dev_tab_isolates_services_and_fits_viewports
    ),
];

const PAGE_JS: &str = include_str!("support/page.js");

fn sample_dock(n: usize) -> Value {
    let services: Vec<Value> = (0..n)
        .map(|i| {
            let status = match i % 5 {
                0 | 1 => "ok",
                2 => "degraded",
                3 => "down",
                _ => "unmonitored",
            };
            let fields = if i % 2 == 0 {
                json!([
                    {"label": "生成中", "value": "1"},
                    {"label": "RAM空き", "value": "36.0 GB"}
                ])
            } else {
                json!([])
            };
            json!({
                "id": format!("svc-{i}"),
                "name": format!("Service {i}"),
                "note": "Short description of the service",
                "icon": "server",
                "link": {"port": 5000 + i},
                "status": status,
                "latency_ms": if status == "unmonitored" { Value::Null } else { json!(4 + i) },
                "fields": fields,
                "actions": [],
                "has_data": true
            })
        })
        .collect();
    json!({
        "title": "Home Dock",
        "checked_at_unix": 1_764_400_000,
        "summary": { "total": n, "monitored": n, "ok": n / 2, "degraded": 1, "down": 1 },
        "groups": [{ "id": "main", "title": "Home Server", "services": services }]
    })
}

async fn lay_dock(page: &Page, dock: Value) {
    page.js(
        "sessionStorage.setItem('test:dock', JSON.stringify(arguments[0]));",
        json!([dock]),
    )
    .await;
}

async fn dock_flows_across_viewports_and_themes(page: Arc<Page>, server: Arc<Server>) {
    lay_dock(&page, sample_dock(18)).await;
    for (width, height) in [(1280, 720), (375, 812), (320, 640)] {
        for theme in ["dark", "light"] {
            let look = format!("{width}x{height} {theme}");
            page.look(theme, width, height).await;
            page.open(&server.url("/")).await;
            page.until(
                &format!("{look}: 18 cards"),
                "return document.querySelectorAll('.card').length === 18;",
                Value::Null,
            )
            .await;
            let metrics = page
                .js(
                    "const boxes = [...document.querySelectorAll('.card')].map((el) => el.getBoundingClientRect()); \
                     const bg = getComputedStyle(document.body).backgroundColor; \
                     return { \
                       scrollWidth: document.documentElement.scrollWidth, \
                       firstTop: boxes[0].top, \
                       visible: boxes.filter((b) => b.top >= 48 && b.bottom <= innerHeight).length, \
                       bg \
                     };",
                    Value::Null,
                )
                .await;
            assert_eq!(
                metrics["scrollWidth"], width,
                "{look}: horizontal overflow detected: {metrics}"
            );
            assert!(
                metrics["firstTop"].as_f64().unwrap() <= 220.0,
                "{look}: first card pushed too far down: {metrics}"
            );
            assert!(
                metrics["visible"].as_u64().unwrap() >= 3,
                "{look}: too few cards visible above the fold: {metrics}"
            );
            let expected_bg = if theme == "dark" {
                "rgb(17, 20, 22)"
            } else {
                "rgb(247, 246, 242)"
            };
            assert_eq!(
                metrics["bg"], expected_bg,
                "{look}: theme background mismatch: {metrics}"
            );
            if width == 375 && theme == "dark" {
                page.wheel(180.0, 400.0, 400.0).await;
                page.until(
                    "document scrolls with wheel",
                    "return scrollY > 100;",
                    Value::Null,
                )
                .await;
            }
        }
    }
}

async fn long_name_and_keyboard(page: Arc<Page>, server: Arc<Server>) {
    page.look("dark", 320, 640).await;
    let long_name = "VeryLongMicroserviceName".repeat(6);
    lay_dock(
        &page,
        json!({
            "title": "Home Dock",
            "checked_at_unix": 100,
            "summary": {"total": 1, "monitored": 1, "ok": 1, "degraded": 0, "down": 0},
            "groups": [{
                "id": "g",
                "title": "Agent Hub",
                "services": [{
                    "id": "long",
                    "name": long_name,
                    "note": "LongNote".repeat(20),
                    "icon": "cpu",
                    "link": {"host": "agent-hub", "port": 8188},
                    "status": "ok",
                    "latency_ms": 5,
                    "fields": [],
                    "actions": [],
                    "has_data": true
                }]
            }]
        }),
    )
    .await;
    page.open(&server.url("/")).await;
    page.until(
        "one card",
        "return document.querySelectorAll('.card').length === 1;",
        Value::Null,
    )
    .await;
    let width = page
        .js("return document.documentElement.scrollWidth;", Value::Null)
        .await;
    assert_eq!(width, 320, "long name widened page to {width}");
    page.js(
        "document.querySelector('button[aria-label=\"メニュー\"]').focus();",
        Value::Null,
    )
    .await;
    page.key("Tab").await;
    let focused = page
        .js(
            "return document.activeElement === document.querySelector('a.card-open');",
            Value::Null,
        )
        .await;
    assert_eq!(focused, json!(true), "service link receives focus via Tab");
}

async fn detail_renders_data_without_overflow(page: Arc<Page>, server: Arc<Server>) {
    page.look("dark", 375, 812).await;
    let detail = json!({
        "checked_at_unix": 100,
        "health_url": "http://127.0.0.1:8188/system_stats",
        "service": {
            "id": "comfyui",
            "name": "ComfyUI",
            "note": "RTX 5060 Ti",
            "icon": "cpu",
            "link": {"host": "agent-hub", "port": 8188},
            "status": "ok",
            "latency_ms": 8,
            "fields": [{"label": "RAM空き", "value": "36.0 GB"}],
            "actions": [{"id": "free", "label": "メモリ解放"}],
            "has_data": true
        },
        "sources": [{
            "name": "system_stats",
            "url": "http://127.0.0.1:8188/system_stats",
            "ok": true,
            "http_status": 200,
            "latency_ms": 8,
            "json": {"long_value": "x".repeat(160)}
        }]
    });
    page.js(
        "sessionStorage.setItem('test:detail:/api/services/comfyui/data', JSON.stringify(arguments[0]));",
        json!([detail]),
    )
    .await;
    page.open(&server.url("/services/comfyui")).await;
    page.until(
        "detail rendered",
        "return document.querySelector('pre.json') !== null;",
        Value::Null,
    )
    .await;
    let width = page
        .js("return document.documentElement.scrollWidth;", Value::Null)
        .await;
    assert_eq!(width, 375, "detail view overflowed 375px viewport: {width}");
}

fn structured_sample_dock() -> Value {
    let pin = |id: &str, name: &str, note: &str, icon: &str, tone: &str, port: u16| {
        json!({
            "id": id,
            "name": name,
            "note": note,
            "icon": icon,
            "pinned": true,
            "tone": tone,
            "link": {"port": port},
            "status": "ok",
            "latency_ms": 5,
            "fields": [],
            "actions": [],
            "has_data": false
        })
    };
    json!({
        "title": "Home Dock",
        "checked_at_unix": 1_764_400_000,
        "summary": { "total": 17, "monitored": 15, "ok": 14, "degraded": 0, "down": 1 },
        "groups": [
            {
                "id": "studio-main",
                "title": "通常スタジオ",
                "kind": "studio",
                "zone": "main",
                "tone": "teal",
                "badge": "MAIN",
                "services": [
                    {"id": "image-desk", "name": "Image", "note": "画像生成", "icon": "image", "link": {"host": "agent-hub", "port": 5020}, "status": "ok", "fields": [{"label": "待機", "value": "0"}], "actions": [], "has_data": true},
                    {"id": "video-desk", "name": "Video", "note": "動画生成", "icon": "film", "link": {"host": "agent-hub", "port": 5018}, "status": "ok", "fields": [{"label": "生成中", "value": "1"}], "actions": [], "has_data": true},
                    {"id": "voice-desk", "name": "Voice", "note": "音声合成", "icon": "mic", "link": {"host": "agent-hub", "port": 5022}, "status": "ok", "fields": [], "actions": [], "has_data": true}
                ]
            },
            {
                "id": "studio-alt",
                "title": "2nd スタジオ",
                "kind": "studio",
                "zone": "alt",
                "tone": "rose",
                "badge": "2nd",
                "services": [
                    {"id": "image-alt", "name": "Image 2", "note": "待機 0", "icon": "image", "link": {"host": "agent-hub", "port": 5021}, "status": "ok", "fields": [{"label": "待機", "value": "0"}], "actions": [], "has_data": true},
                    {"id": "video-alt", "name": "Video 2", "note": "待機 0", "icon": "film", "link": {"host": "agent-hub", "port": 5019}, "status": "ok", "fields": [{"label": "待機", "value": "0"}], "actions": [], "has_data": true},
                    {"id": "voice-alt", "name": "Voice 2", "note": "準備 OK", "icon": "mic", "link": {"host": "agent-hub", "port": 5023}, "status": "ok", "fields": [], "actions": [], "has_data": true}
                ]
            },
            {
                "id": "life",
                "title": "暮らし",
                "kind": "apps",
                "tab": "life",
                "services": [
                    pin("novel", "Novel", "小説リーダー", "book", "blue", 5001),
                    pin("youtube", "YouTube", "購読フィード", "play", "rose", 5002),
                    pin("news", "News", "新着まとめ", "globe", "amber", 5003),
                    pin("5ch", "5ch", "スレッド", "message-square", "slate", 5004),
                    pin("agent-talk", "Agent Talk", "エージェント", "terminal", "teal", 5005),
                    pin("depot", "Depot", "成果物一覧", "box", "teal", 5015),
                    pin("home-link", "Home Link", "家電操作", "sliders", "blue", 5007),
                    pin("todo", "ToDo", "タスク", "check-square", "amber", 5009)
                ]
            },
            {
                "id": "monitor",
                "title": "GPU・推論インフラ",
                "kind": "monitor",
                "tab": "monitor",
                "services": [
                    {"id": "comfy-router", "name": "Comfy Router", "note": "GPU ルーター", "icon": "cpu", "link": {"host": "agent-hub", "port": 8187}, "status": "ok", "latency_ms": 12, "fields": [{"label": "RAM空き", "value": "28.4 GB"}], "actions": [{"id": "free-all", "label": "全 GPU 解放"}], "has_data": true},
                    {"id": "comfy-5060", "name": "ComfyUI (5060 Ti)", "note": "GPU 0", "icon": "sparkles", "link": {"host": "agent-hub", "port": 8188}, "status": "down", "error": "接続できません", "fields": [], "actions": [{"id": "free", "label": "メモリ解放"}], "has_data": true}
                ]
            }
        ]
    })
}

async fn structured_home_fits_mobile_and_separates_zones_and_monitor(
    page: Arc<Page>,
    server: Arc<Server>,
) {
    lay_dock(&page, structured_sample_dock()).await;
    for (width, height) in [(390, 844), (375, 812), (768, 1024), (1280, 720)] {
        for theme in ["dark", "light"] {
            let look = format!("{width}x{height} {theme}");
            page.look(theme, width, height).await;
            page.open(&server.url("/")).await;
            page.until(
                &format!("{look}: structured home loaded"),
                "return document.querySelectorAll('.studio-box').length === 2 && document.querySelectorAll('.pin-tile').length === 8;",
                Value::Null,
            )
            .await;
            let metrics = page
                .js(
                    "return { \
                       scrollWidth: document.documentElement.scrollWidth, \
                       scrollHeight: document.documentElement.scrollHeight, \
                       monitorCards: document.querySelectorAll('.monitor-card').length, \
                       devTabs: [...document.querySelectorAll('[role=\"tab\"]')].filter((b) => b.textContent.includes('開発')).length \
                     };",
                    Value::Null,
                )
                .await;
            assert_eq!(
                metrics["scrollWidth"], width,
                "{look}: horizontal overflow: {metrics}"
            );
            assert_eq!(
                metrics["monitorCards"], 0,
                "{look}: monitor cards must not appear on home tab"
            );
            assert_eq!(
                metrics["devTabs"], 0,
                "{look}: dev tab must stay hidden when no tab:dev group exists"
            );
            if width == 390 && height == 844 {
                assert!(
                    metrics["scrollHeight"].as_u64().unwrap() <= 844,
                    "{look}: home tab exceeded 1 screen height: {metrics}"
                );
            }
        }
    }

    page.look("dark", 390, 844).await;
    page.open(&server.url("/")).await;
    page.until(
        "two studios visible",
        "return document.querySelectorAll('.studio-box').length === 2;",
        Value::Null,
    )
    .await;
    page.js("document.querySelector('.seg-main').click();", Value::Null)
        .await;
    page.until(
        "main zone only",
        "return document.querySelectorAll('.studio-box').length === 1 && document.querySelector('.studio-box').dataset.zone === 'main';",
        Value::Null,
    )
    .await;
    page.js(
        "[...document.querySelectorAll('.bottom-tab')].find((b) => b.textContent.includes('監視')).click();",
        Value::Null,
    )
    .await;
    page.until(
        "monitor tab renders cards",
        "return document.querySelectorAll('.monitor-card').length === 2;",
        Value::Null,
    )
    .await;
}

fn home_bundle_sample_dock() -> Value {
    let app = |id: &str, name: &str, icon: &str, tone: &str, port: u16, pinned: bool| {
        json!({
            "id": id,
            "name": name,
            "note": "説明",
            "icon": icon,
            "pinned": pinned,
            "tone": tone,
            "link": {"port": port},
            "status": "ok",
            "latency_ms": 5,
            "fields": [],
            "actions": [],
            "has_data": false
        })
    };
    json!({
        "title": "Home Dock",
        "checked_at_unix": 1_764_400_000,
        "summary": { "total": 10, "monitored": 10, "ok": 10, "degraded": 0, "down": 0 },
        "groups": [
            {
                "id": "studio-main",
                "title": "通常スタジオ",
                "kind": "studio",
                "zone": "main",
                "tone": "teal",
                "badge": "MAIN",
                "services": [app("image-desk", "Image Desk", "image", "teal", 5020, false)]
            },
            {
                "id": "home-economy",
                "title": "家計・タスク管理",
                "kind": "apps",
                "tab": "home",
                "services": [
                    app("home-butler", "Home Butler", "sparkles", "teal", 5022, false),
                    app("todo", "ToDo", "check-square", "amber", 5009, false),
                    app("money-ledger", "Money Ledger", "activity", "teal", 5014, false)
                ]
            },
            {
                "id": "web-services",
                "title": "Web サービス",
                "kind": "apps",
                "tab": "home",
                "services": [
                    app("novel", "Novel", "book", "blue", 5001, false),
                    app("5ch", "5ch", "message-square", "slate", 5002, false),
                    app("youtube", "YouTube Feed", "play", "rose", 5003, false)
                ]
            },
            {
                "id": "daily",
                "title": "日常・ツール",
                "kind": "apps",
                "tab": "life",
                "services": [app("news", "News", "globe", "amber", 5004, true)]
            },
            {
                "id": "studio-diy",
                "title": "DIY",
                "kind": "apps",
                "tab": "studio",
                "services": [
                    app("orca-server", "OrcaServer", "printer", "teal", 5008, false),
                    app("scad-live", "SCAD Live", "box", "teal", 5003, false),
                    app("label", "Label", "tag", "amber", 5006, false)
                ]
            }
        ]
    })
}

async fn home_tab_bundles_render_in_order_without_overflow(page: Arc<Page>, server: Arc<Server>) {
    lay_dock(&page, home_bundle_sample_dock()).await;

    for (width, height) in [(375, 812), (1280, 720)] {
        page.look("dark", width, height).await;
        page.open(&server.url("/")).await;
        page.until(
            "home bundles rendered",
            "return document.querySelectorAll('.home-section').length === 4;",
            Value::Null,
        )
        .await;
        let metrics = page
            .js(
                "return { \
                   scrollWidth: document.documentElement.scrollWidth, \
                   headings: [...document.querySelectorAll('.home-section h2')].map((el) => el.textContent), \
                   colsBtns: document.querySelectorAll('.cols-btn').length \
                 };",
                Value::Null,
            )
            .await;
        assert_eq!(
            metrics["scrollWidth"], width,
            "overflow at {width}: {metrics}"
        );
        assert_eq!(
            metrics["headings"],
            json!([
                "制作スタジオ",
                "家計・タスク管理",
                "Web サービス",
                "よく使うアプリ"
            ]),
            "unexpected home section heading order: {metrics}"
        );
        assert_eq!(
            metrics["colsBtns"], 1,
            "expected a single column toggle button on home tab: {metrics}"
        );
    }

    page.js(
        "[...document.querySelectorAll('.desktop-tab')].find((b) => b.textContent.includes('制作')).click();",
        Value::Null,
    )
    .await;
    page.until(
        "studio tab shows DIY at the end",
        "return [...document.querySelectorAll('.group h2')].map((el) => el.textContent).at(-1) === 'DIY';",
        Value::Null,
    )
    .await;
}

fn dev_tab_sample_dock() -> Value {
    let mut dock = structured_sample_dock();
    dock["groups"].as_array_mut().unwrap().push(json!({
        "id": "dev-agents",
        "title": "開発・エージェント",
        "kind": "apps",
        "tab": "dev",
        "tone": "teal",
        "services": [
            {
                "id": "agent-talk-dev",
                "name": "Agent Talk",
                "note": "エージェント対話 UI",
                "icon": "terminal",
                "pinned": true,
                "tone": "teal",
                "link": {"host": "agent-hub", "port": 5002},
                "status": "ok",
                "latency_ms": 6,
                "fields": [{"label": "セッション", "value": "3"}],
                "actions": [],
                "has_data": true
            },
            {
                "id": "hermes-agent",
                "name": "Hermes Agent",
                "note": "自律エージェント",
                "icon": "cpu",
                "tone": "blue",
                "link": {"host": "agent-hub", "port": 5030},
                "status": "ok",
                "latency_ms": 9,
                "fields": [{"label": "稼働", "value": "待機中"}],
                "actions": [],
                "has_data": true
            }
        ]
    }));
    dock
}

async fn assert_dev_tab_viewport(
    page: &Page,
    server: &Server,
    theme: &str,
    width: u32,
    height: u32,
) {
    let is_mobile = width < 768;
    let tab_selector = if is_mobile {
        ".bottom-tab"
    } else {
        ".desktop-tab"
    };
    let look = format!("{width}x{height} {theme}");
    page.look(theme, width, height).await;
    page.open(&server.url("/")).await;
    page.until(
        &format!("{look}: five tabs rendered"),
        "const sel = arguments[0]; return document.querySelectorAll(sel).length === 5;",
        json!([tab_selector]),
    )
    .await;

    let bar_metrics = page
        .js(
            "const sel = arguments[0]; \
             const rects = [...document.querySelectorAll(sel)].map((el) => el.getBoundingClientRect()); \
             const tops = new Set(rects.map((r) => Math.round(r.top))); \
             return { \
               scrollWidth: document.documentElement.scrollWidth, \
               rows: tops.size, \
               minWidth: Math.min(...rects.map((r) => r.width)), \
               minHeight: Math.min(...rects.map((r) => r.height)) \
             };",
            json!([tab_selector]),
        )
        .await;
    assert_eq!(
        bar_metrics["scrollWidth"], width,
        "{look}: horizontal overflow on home tab: {bar_metrics}"
    );
    assert_eq!(
        bar_metrics["rows"], 1,
        "{look}: tab bar wrapped onto multiple rows: {bar_metrics}"
    );
    if is_mobile {
        assert!(
            bar_metrics["minWidth"].as_f64().unwrap() >= 48.0
                && bar_metrics["minHeight"].as_f64().unwrap() >= 48.0,
            "{look}: mobile tab target below 48px: {bar_metrics}"
        );
    }

    page.js(
        "const sel = arguments[0]; \
         [...document.querySelectorAll(sel)].find((b) => b.textContent.includes('開発')).click();",
        json!([tab_selector]),
    )
    .await;
    page.until(
        &format!("{look}: dev tab shows Hermes Agent"),
        "return document.body.textContent.includes('Hermes Agent') && document.querySelectorAll('.card').length === 2;",
        Value::Null,
    )
    .await;
    let dev_width = page
        .js("return document.documentElement.scrollWidth;", Value::Null)
        .await;
    assert_eq!(
        dev_width, width,
        "{look}: horizontal overflow on dev tab: {dev_width}"
    );

    page.js(
        "const sel = arguments[0]; \
         [...document.querySelectorAll(sel)].find((b) => b.textContent.includes('暮らし')).click();",
        json!([tab_selector]),
    )
    .await;
    page.until(
        &format!("{look}: life tab excludes Hermes Agent"),
        "return document.body.textContent.includes('Novel') && !document.body.textContent.includes('Hermes Agent');",
        Value::Null,
    )
    .await;

    page.js(
        "const sel = arguments[0]; \
         [...document.querySelectorAll(sel)].find((b) => b.textContent.includes('監視')).click();",
        json!([tab_selector]),
    )
    .await;
    page.until(
        &format!("{look}: monitor tab excludes Hermes Agent"),
        "return document.querySelectorAll('.monitor-card').length === 2 && !document.body.textContent.includes('Hermes Agent');",
        Value::Null,
    )
    .await;
}

async fn dev_tab_isolates_services_and_fits_viewports(page: Arc<Page>, server: Arc<Server>) {
    lay_dock(&page, dev_tab_sample_dock()).await;

    for (width, height) in [(320, 640), (375, 812), (768, 1024), (1280, 720)] {
        for theme in ["dark", "light"] {
            assert_dev_tab_viewport(&page, &server, theme, width, height).await;
        }
    }

    // Verify desktop keyboard ArrowRight navigation reaches the dev tab and moves focus.
    page.look("dark", 1280, 720).await;
    page.open(&server.url("/")).await;
    page.until(
        "desktop tabs ready",
        "return document.querySelectorAll('.desktop-tab').length === 5;",
        Value::Null,
    )
    .await;
    page.js(
        "document.querySelector('.desktop-tab').focus();",
        Value::Null,
    )
    .await;
    page.key("ArrowRight").await;
    page.key("ArrowRight").await;
    page.until(
        "ArrowRight twice selects and focuses dev tab",
        "const active = document.activeElement; \
         return active && active.textContent.includes('開発') && active.getAttribute('aria-selected') === 'true' \
             && document.body.textContent.includes('Hermes Agent');",
        Value::Null,
    )
    .await;

    // Verify empty tab:dev group renders clean empty state without overflow.
    let mut empty_dev = structured_sample_dock();
    empty_dev["groups"].as_array_mut().unwrap().push(json!({
        "id": "dev-empty",
        "title": "開発・エージェント",
        "kind": "apps",
        "tab": "dev",
        "services": []
    }));
    lay_dock(&page, empty_dev).await;
    page.look("dark", 375, 812).await;
    page.open(&server.url("/")).await;
    page.until(
        "empty dev tab button visible",
        "return [...document.querySelectorAll('.bottom-tab')].some((b) => b.textContent.includes('開発'));",
        Value::Null,
    )
    .await;
    page.js(
        "[...document.querySelectorAll('.bottom-tab')].find((b) => b.textContent.includes('開発')).click();",
        Value::Null,
    )
    .await;
    page.until(
        "empty dev state displayed",
        "return document.body.textContent.includes('開発サービスがありません') && document.documentElement.scrollWidth === 375;",
        Value::Null,
    )
    .await;
}

fn chosen(args: &[String]) -> impl Fn(&str) -> bool {
    let mut words = Vec::new();
    let mut skipped = Vec::new();
    let mut exact = false;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--skip" => skipped.extend(args.next().cloned()),
            "--exact" => exact = true,
            option if option.starts_with('-') => {}
            word => words.push(word.to_owned()),
        }
    }
    move |title: &str| {
        let holds = |word: &String| {
            if exact {
                title == word
            } else {
                title.contains(word.as_str())
            }
        };
        (words.is_empty() || words.iter().any(holds)) && !skipped.iter().any(holds)
    }
}

fn said(panic: &(dyn std::any::Any + Send)) -> String {
    panic
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| panic.downcast_ref::<&str>().map(|&said| said.to_owned()))
        .unwrap_or_default()
}

#[tokio::main]
async fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let chosen = chosen(&args);
    let tests: Vec<&Test> = TESTS.iter().filter(|test| chosen(test.0)).collect();
    if args.iter().any(|arg| arg == "--list") {
        for (title, _) in &tests {
            println!("{title}: test");
        }
        return std::process::ExitCode::SUCCESS;
    }
    println!("\nrunning {} tests", tests.len());
    if tests.is_empty() {
        return std::process::ExitCode::SUCCESS;
    }
    let began = Instant::now();
    let server = Arc::new(Server::start().await);
    let browser = Arc::new(Browser::start().await);
    let limit = Arc::new(Semaphore::new(CONCURRENCY));

    let mut handles = Vec::with_capacity(tests.len());
    for &(title, test) in &tests {
        let server = Arc::clone(&server);
        let browser = Arc::clone(&browser);
        let limit = Arc::clone(&limit);
        handles.push(tokio::spawn(async move {
            let _permit = limit.acquire_owned().await.unwrap();
            let page = Arc::new(browser.new_page(&[PAGE_JS]).await);
            page.open(&server.url("/healthz")).await;
            page.look("dark", 1280, 720).await;
            let started = Instant::now();
            let ran = tokio::spawn(test(Arc::clone(&page), Arc::clone(&server))).await;
            let took = started.elapsed().as_secs_f64();
            page.close().await;
            (title, ran, took)
        }));
    }

    let mut failed = Vec::new();
    for handle in handles {
        let (title, ran, took) = handle.await.unwrap();
        match ran {
            Ok(()) => println!("test {title} ... ok ({took:.2}s)"),
            Err(error) => {
                println!("test {title} ... FAILED: {}", said(&*error.into_panic()));
                failed.push(title);
            }
        }
    }
    Arc::try_unwrap(browser).ok().unwrap().close().await;
    let seconds = began.elapsed().as_secs_f64();
    if failed.is_empty() {
        println!(
            "\ntest result: ok. {} passed; 0 failed; finished in {seconds:.2}s\n",
            tests.len()
        );
        std::process::ExitCode::SUCCESS
    } else {
        println!("\nfailures:");
        for title in &failed {
            println!("    {title}");
        }
        println!(
            "\ntest result: FAILED. {} passed; {} failed; finished in {seconds:.2}s\n",
            tests.len() - failed.len(),
            failed.len()
        );
        std::process::ExitCode::from(101)
    }
}
