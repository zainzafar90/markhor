#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "support/test-tailnet-rig.rs"]
mod rig;

use markhor_server::tailnet::loopback::Listening;
use markhor_server::tailnet::switch::switch_on;
use rig::{RUNNING, fake, free_port, refused, router, serving, status_line, write_program};
use tokio::sync::watch;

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
