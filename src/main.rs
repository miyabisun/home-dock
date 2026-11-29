mod logging;
mod port;

use home_dock::{config, probe::DockState};
use std::{
    error::Error,
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::Arc,
};
use tokio::net::TcpListener;
use tracing::info;

const DEFAULT_CONFIG: &str = "/etc/home-dock/dock.yaml";

fn load_config(path: &Path) -> Result<config::Config, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    config::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--version" | "-V") => {
            println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        Some("--check") => {
            let path = args
                .get(1)
                .map(PathBuf::from)
                .or_else(|| std::env::var("DOCK_CONFIG").ok().map(PathBuf::from))
                .unwrap_or_else(|| PathBuf::from(DEFAULT_CONFIG));
            match load_config(&path) {
                Ok(cfg) => {
                    let count: usize = cfg.groups.iter().map(|g| g.services.len()).sum();
                    println!(
                        "{}: {} group(s), {} service(s), ok",
                        path.display(),
                        cfg.groups.len(),
                        count
                    );
                    return Ok(());
                }
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
            }
        }
        _ => {}
    }

    let config_path = args
        .first()
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var("DOCK_CONFIG")
                .ok()
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        })
        .unwrap_or_else(|| PathBuf::from(DEFAULT_CONFIG));
    let cfg = load_config(&config_path).map_err(|e| {
        eprintln!("{e}");
        e
    })?;

    logging::init();
    let state = Arc::new(DockState::new(cfg));

    // Initial background probe + periodic polling so requests answer immediately from cache.
    let poller = state.clone();
    tokio::spawn(async move {
        let interval = poller.poll_interval();
        loop {
            poller.refresh_all().await;
            tokio::time::sleep(interval).await;
        }
    });

    #[cfg(unix)]
    if let Some(socket_path) = std::env::var_os("UNIX_SOCKET").filter(|v| !v.is_empty()) {
        let socket_path = PathBuf::from(socket_path);
        serve_unix(&socket_path, &config_path, state).await?;
        info!("server stopped");
        return Ok(());
    }

    let bind_addr = SocketAddr::from(([0, 0, 0, 0], port::from_env()?));
    let listener = TcpListener::bind(bind_addr).await?;
    info!(%bind_addr, config = %config_path.display(), "server listening");

    axum::serve(listener, home_dock::app(state))
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    info!("server stopped");
    Ok(())
}

#[cfg(unix)]
async fn serve_unix(
    socket_path: &Path,
    config_path: &Path,
    state: Arc<DockState>,
) -> Result<(), Box<dyn Error>> {
    use std::os::unix::fs::PermissionsExt;
    use tokio::net::UnixListener;

    if let Err(err) = std::fs::remove_file(socket_path)
        && err.kind() != std::io::ErrorKind::NotFound
    {
        return Err(err.into());
    }
    let listener = UnixListener::bind(socket_path)?;
    std::fs::set_permissions(socket_path, std::fs::Permissions::from_mode(0o666))?;
    info!(socket = %socket_path.display(), config = %config_path.display(), "server listening");

    let result = axum::serve(listener, home_dock::app(state))
        .with_graceful_shutdown(shutdown_signal())
        .await;
    let _ = std::fs::remove_file(socket_path);
    result.map_err(Into::into)
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl-C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }

    info!("shutdown signal received");
}
