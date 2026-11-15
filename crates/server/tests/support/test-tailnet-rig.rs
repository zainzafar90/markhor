#![allow(dead_code)]

use std::net::SocketAddr;
use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

use axum::Router;
use axum::extract::ConnectInfo;
use axum::routing::get;
use markhor_server::tailnet::cli::{Deadlines, Tailscale};
use markhor_server::tailnet::fd_gate;
use markhor_server::tailnet::switch::Serving;
use tempfile::TempDir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::watch;

pub const SCRIPT: &str = r#"case "$1 $2" in
  "status --json") cat "$d/status.json" ;;
  "serve status") cat "$d/serve.json" ;;
  "serve --bg") printf '{"Web":{"box.tail1.ts.net:443":{"Handlers":{"/":{"Proxy":"%s"}}}}}' "$4" > "$d/serve.json"; echo "$@" > "$d/log" ;;
  "serve --https=443") echo '{}' > "$d/serve.json"; echo "$@" > "$d/log" ;;
  *) exit 2 ;;
esac
"#;

pub const RUNNING: &str =
    r#"{"BackendState":"Running","Self":{"DNSName":"box.tail1.ts.net.","CapMap":{"https":null}}}"#;

pub fn write_program(dir: &TempDir, body: &str) {
    let program = dir.path().join("tailscale");

    std::fs::write(&program, format!("#!/bin/sh\nd=$(dirname \"$0\")\n{body}")).unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
}

pub fn fake(status: &str, serve: &str) -> (TempDir, Tailscale) {
    let dir = tempfile::tempdir().unwrap();

    write_program(&dir, SCRIPT);
    std::fs::write(dir.path().join("status.json"), status).unwrap();
    std::fs::write(dir.path().join("serve.json"), serve).unwrap();

    let mut tailscale = Tailscale::at(dir.path().join("tailscale"));

    /* load must not read as a timeout */
    tailscale.deadlines = Deadlines {
        read: Duration::from_secs(120),
        change: Duration::from_secs(120),
    };

    (dir, tailscale)
}

pub fn logged(dir: &TempDir) -> String {
    std::fs::read_to_string(dir.path().join("log")).unwrap_or_default()
}

/* gated: no child inherits the probe */
pub fn free_port() -> u16 {
    let _gate = fd_gate::spawning();
    let probe = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();

    probe.local_addr().unwrap().port()
}

/* a tailnet bind, never bound in tests */
pub fn tailnet_listen(port: u16) -> SocketAddr {
    SocketAddr::from(([100, 64, 0, 9], port))
}

pub fn loopback(port: u16) -> SocketAddr {
    SocketAddr::from(([127, 0, 0, 1], port))
}

pub fn router() -> Router {
    Router::new().route("/hi", get(|| async { "hi" })).route(
        "/peer",
        get(|ConnectInfo(peer): ConnectInfo<SocketAddr>| async move { peer.to_string() }),
    )
}

pub fn serving<'a>(
    tailscale: &'a Tailscale,
    port: u16,
    shutdown: &watch::Receiver<bool>,
) -> Serving<'a> {
    Serving {
        tailscale: Some(tailscale),
        listen: tailnet_listen(port),
        shutdown: shutdown.clone(),
    }
}

pub async fn status_line(port: u16, path: &str) -> String {
    let mut stream = TcpStream::connect(loopback(port)).await.unwrap();
    let head = format!(
        "GET {path} HTTP/1.1\r\nHost: x\r\nX-Forwarded-For: 127.0.0.1\r\nTailscale-User-Login: owner@x\r\nConnection: close\r\n\r\n"
    );
    let mut reply = String::new();

    stream.write_all(head.as_bytes()).await.unwrap();
    tokio::time::timeout(Duration::from_secs(30), stream.read_to_string(&mut reply))
        .await
        .expect("the listener never answered")
        .unwrap();

    reply.lines().next().unwrap_or_default().to_owned()
}

/* close is awaited; a closed port refuses at once */
pub async fn refused(port: u16) -> bool {
    TcpStream::connect(loopback(port)).await.is_err()
}
