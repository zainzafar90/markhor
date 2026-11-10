use std::os::unix::fs::PermissionsExt;

use tokio::net::TcpListener;
use tokio::sync::watch;

use super::loopback_tests::{free_port, loopback, refused, router, serving, status_line};
use super::tests::{RUNNING, fake};
use crate::tailnet::loopback::{Listening, close, open};
use crate::tailnet::switch::switch_on;

fn write_program(dir: &tempfile::TempDir, body: &str) {
    let program = dir.path().join("tailscale");

    std::fs::write(&program, format!("#!/bin/sh\nd=$(dirname \"$0\")\n{body}")).unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/* Serve is written, then the command reports failure */
const WRITES_THEN_FAILS: &str = r#"case "$1 $2" in
  "status --json") cat "$d/status.json" ;;
  "serve status") cat "$d/serve.json" ;;
  "serve --bg") printf '{"Web":{"box.tail1.ts.net:443":{"Handlers":{"/":{"Proxy":"%s"}}}}}' "$4" > "$d/serve.json"; exit 1 ;;
  *) exit 2 ;;
esac
"#;

const REJECTS: &str = r#"case "$1 $2" in
  "status --json") cat "$d/status.json" ;;
  "serve status") cat "$d/serve.json" ;;
  *) exit 1 ;;
esac
"#;

#[tokio::test]
async fn an_error_after_serve_was_written_keeps_the_listener() {
    let (_stop, shutdown) = watch::channel(false);
    let (dir, tailscale) = fake(RUNNING, "{}");
    let listening = Listening::default();
    let port = free_port();
    let mut slot = listening.slot().await;

    write_program(&dir, WRITES_THEN_FAILS);

    let result = switch_on(&mut slot, serving(&tailscale, port, &shutdown), router).await;

    assert!(result.is_err());
    assert!(slot.is_some());
    assert!(status_line(port, "/hi").await.contains("200"));
}

#[tokio::test]
async fn a_rejected_serve_command_closes_the_listener() {
    let (_stop, shutdown) = watch::channel(false);
    let (dir, tailscale) = fake(RUNNING, "{}");
    let listening = Listening::default();
    let port = free_port();
    let mut slot = listening.slot().await;

    write_program(&dir, REJECTS);

    let result = switch_on(&mut slot, serving(&tailscale, port, &shutdown), router).await;

    assert!(result.is_err());
    assert!(slot.is_none());
    assert!(refused(port).await, "the listener is still open");
}

#[tokio::test]
async fn close_then_open_on_the_same_address_never_collides() {
    let (_stop, shutdown) = watch::channel(false);
    let listening = Listening::default();
    let port = free_port();
    let listen = super::loopback_tests::tailnet_listen(port);
    let mut slot = listening.slot().await;

    for round in 0..50 {
        let opened = open(&mut slot, listen, router, shutdown.clone()).await;

        assert_eq!(opened, Ok(true), "round {round}");
        close(&mut slot).await;
        assert!(
            TcpListener::bind(loopback(port)).await.is_ok(),
            "round {round}: socket not released"
        );
    }
}
