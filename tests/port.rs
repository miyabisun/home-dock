use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn write_config(dir: &Path) -> std::path::PathBuf {
    let path = dir.join("dock.yaml");
    std::fs::write(
        &path,
        "groups:\n  - id: g\n    title: G\n    services:\n      - id: a\n        name: A\n        link: { port: 80 }\n",
    )
    .expect("write dock.yaml");
    path
}

fn command(config: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_home-dock"));
    command
        .env_remove("PORT")
        .env_remove("UNIX_SOCKET")
        .env("LOG_LEVEL", "off")
        .env("DOCK_CONFIG", config);
    command
}

#[test]
fn port_selects_http_listener_and_legacy_address_is_ignored() {
    let dir = tempfile::tempdir().expect("tempdir");
    let config = write_config(dir.path());
    let legacy = TcpListener::bind("127.0.0.1:0").expect("legacy bind");
    for _ in 0..2 {
        let reservation = TcpListener::bind("127.0.0.1:0").expect("reserve");
        let address = reservation.local_addr().expect("addr");
        drop(reservation);
        let mut command = command(&config);

        let mut server = Server(
            command
                .env("PORT", address.port().to_string())
                .env(
                    "APP_BIND_ADDR",
                    legacy.local_addr().expect("legacy addr").to_string(),
                )
                .stdout(Stdio::null())
                .spawn()
                .expect("spawn"),
        );
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut stream = loop {
            assert!(
                server.0.try_wait().expect("try_wait").is_none(),
                "server exited early"
            );
            if let Ok(stream) = TcpStream::connect(address) {
                break stream;
            }
            assert!(Instant::now() < deadline, "PORT listener did not start");
            thread::sleep(Duration::from_millis(20));
        };
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .expect("timeout");
        stream
            .write_all(b"GET /healthz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .expect("write");
        let mut response = String::new();
        stream.read_to_string(&mut response).expect("read");
        assert!(response.starts_with("HTTP/1.1 200"), "{response}");
        assert!(response.ends_with("\r\n\r\nok\n"), "{response}");
    }
}

#[test]
fn invalid_port_fails_startup_with_an_explicit_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    let config = write_config(dir.path());
    for port in [
        "",
        "0",
        "65536",
        "abc",
        "-1",
        "+3000",
        " 3000",
        "3000 ",
        "127.0.0.1:3000",
    ] {
        let mut command = command(&config);

        let mut server = Server(
            command
                .env("PORT", port)
                .env("APP_BIND_ADDR", "invalid-legacy-address")
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
                .expect("spawn"),
        );
        let deadline = Instant::now() + Duration::from_secs(5);
        let status = loop {
            if let Some(status) = server.0.try_wait().expect("try_wait") {
                break status;
            }
            assert!(
                Instant::now() < deadline,
                "invalid PORT {port:?} did not fail"
            );
            thread::sleep(Duration::from_millis(10));
        };
        assert!(!status.success(), "invalid PORT {port:?} succeeded");
        let mut error = String::new();
        server
            .0
            .stderr
            .take()
            .expect("stderr")
            .read_to_string(&mut error)
            .expect("read stderr");
        assert!(error.contains("PORT"), "{port:?}: {error}");
    }
}

#[cfg(unix)]
#[test]
fn unix_socket_serves_healthz_replaces_stale_file_and_sets_permissions() {
    use std::os::unix::{fs::PermissionsExt, net::UnixStream};

    let dir = tempfile::tempdir().expect("tempdir");
    let config = write_config(dir.path());
    let sock = dir.path().join("dock.sock");
    std::fs::write(&sock, b"stale").expect("write stale file");

    let mut server = Server(
        command(&config)
            .env("UNIX_SOCKET", &sock)
            .stdout(Stdio::null())
            .spawn()
            .expect("spawn"),
    );

    let deadline = Instant::now() + Duration::from_secs(10);
    let mut stream = loop {
        assert!(
            server.0.try_wait().expect("try_wait").is_none(),
            "server exited early"
        );
        if let Ok(stream) = UnixStream::connect(&sock) {
            break stream;
        }
        assert!(
            Instant::now() < deadline,
            "UNIX_SOCKET listener did not start"
        );
        thread::sleep(Duration::from_millis(20));
    };

    let mode = std::fs::metadata(&sock)
        .expect("socket metadata")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o666, "socket must allow peer proxy container access");

    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("timeout");
    stream
        .write_all(b"GET /healthz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .expect("write");
    let mut response = String::new();
    stream.read_to_string(&mut response).expect("read");
    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    assert!(response.ends_with("\r\n\r\nok\n"), "{response}");
}
