//! The real binary of home-dock for the page tests, on a free port with a sample config.
use std::{
    fs::File,
    net::TcpListener,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

pub const TRIES: usize = 5;

pub fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

pub struct Server {
    child: Child,
    pub port: u16,
    _dir: tempfile::TempDir,
}

impl Server {
    pub async fn start() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("dock.yaml");
        std::fs::write(
            &config,
            "title: Home Dock\ngroups:\n  - id: core\n    title: Core\n    services:\n      - id: sample\n        name: Sample\n        link: { port: 8080 }\n",
        )
        .unwrap();
        let log = dir.path().join("server.log");
        for _ in 0..TRIES {
            let port = free_port();
            let mut child = Command::new(env!("CARGO_BIN_EXE_home-dock"))
                .current_dir(dir.path())
                .env("PORT", port.to_string())
                .env("LOG_LEVEL", "info")
                .env("DOCK_CONFIG", &config)
                .stdout(File::create(&log).unwrap())
                .stderr(Stdio::null())
                .spawn()
                .unwrap();
            let deadline = Instant::now() + Duration::from_secs(20);
            let ended = loop {
                let said = std::fs::read_to_string(&log).unwrap_or_default();
                if said.contains("server listening") {
                    break false;
                }
                if child.try_wait().unwrap().is_some() {
                    break true;
                }
                assert!(Instant::now() < deadline, "the server did not come up");
                tokio::time::sleep(Duration::from_millis(20)).await;
            };
            if !ended {
                return Self {
                    child,
                    port,
                    _dir: dir,
                };
            }
        }
        panic!("the server did not start");
    }

    pub fn url(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{path}", self.port)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
