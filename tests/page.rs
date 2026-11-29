//! Real-browser verification of Home Dock in Chromium via `ChromeDriver`.
#![allow(clippy::unwrap_used)]
use serde_json::{Value, json};
use std::{future::Future, pin::Pin, sync::Arc, time::Instant};

use browser::Page;
use server::Server;

#[path = "support/browser.rs"]
mod browser;
#[path = "support/server.rs"]
mod server;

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
                "rgb(25, 25, 25)"
            } else {
                "rgb(250, 246, 239)"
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
        "document.querySelector('input[type=search]').focus();",
        Value::Null,
    )
    .await;
    page.key("Tab").await;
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
    let page = Arc::new(Page::start(&[PAGE_JS]).await);
    let mut failed = Vec::new();
    for (title, test) in &tests {
        page.open(&server.url("/healthz")).await;
        page.js("localStorage.clear(); sessionStorage.clear();", Value::Null)
            .await;
        page.look("dark", 1280, 720).await;
        let began = Instant::now();
        let ran = tokio::spawn(test(page.clone(), server.clone())).await;
        let took = began.elapsed().as_secs_f64();
        match ran {
            Ok(()) => println!("test {title} ... ok ({took:.2}s)"),
            Err(error) => {
                println!("test {title} ... FAILED: {}", said(&*error.into_panic()));
                failed.push(*title);
            }
        }
    }
    let page = Arc::try_unwrap(page).ok().unwrap();
    page.close().await;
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
