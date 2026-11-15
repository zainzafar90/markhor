#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "support/test-tailnet-rig.rs"]
mod rig;

use markhor_server::tailnet::loopback::{Listening, open};
use markhor_server::tailnet::state::Phase;
use markhor_server::tailnet::switch::{settle, switch_off, switch_on};
use rig::{
    RUNNING, fake, free_port, logged, loopback, refused, router, serving, status_line,
    tailnet_listen,
};
use tokio::sync::watch;

#[tokio::test]
async fn forged_forwarded_headers_give_no_peer_address() {
    let (_stop, shutdown) = watch::channel(false);
    let listening = Listening::default();
    let port = free_port();
    let mut slot = listening.slot().await;

    assert_eq!(
        open(&mut slot, tailnet_listen(port), router, shutdown).await,
        Ok(true)
    );
    assert!(status_line(port, "/hi").await.contains("200"));
    assert!(status_line(port, "/peer").await.contains("500"));
}

#[tokio::test]
async fn a_loopback_bind_needs_no_second_listener() {
    let (_stop, shutdown) = watch::channel(false);
    let listening = Listening::default();
    let mut slot = listening.slot().await;

    assert_eq!(
        open(&mut slot, loopback(free_port()), router, shutdown).await,
        Ok(false)
    );
    assert!(slot.is_none());
}

#[tokio::test]
async fn turning_off_removes_serve_and_closes_the_listener() {
    let (_stop, shutdown) = watch::channel(false);
    let (dir, tailscale) = fake(RUNNING, "{}");
    let listening = Listening::default();
    let port = free_port();
    let mut slot = listening.slot().await;

    let on = switch_on(&mut slot, serving(&tailscale, port, &shutdown), router).await;
    assert_eq!(on.map(|state| state.phase), Ok(Phase::On));
    assert!(logged(&dir).contains(&format!("http://127.0.0.1:{port}")));
    assert!(status_line(port, "/hi").await.contains("200"));

    let off = switch_off(&mut slot, serving(&tailscale, port, &shutdown)).await;
    assert_eq!(off.map(|state| state.phase), Ok(Phase::Off));
    assert!(logged(&dir).contains("off"));
    assert!(slot.is_none());
    assert!(refused(port).await, "the listener is still open");
}

#[tokio::test]
async fn a_taken_port_leaves_serve_off() {
    let (_stop, shutdown) = watch::channel(false);
    let (dir, tailscale) = fake(RUNNING, "{}");
    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = taken.local_addr().unwrap().port();
    let listening = Listening::default();
    let mut slot = listening.slot().await;

    let error = switch_on(&mut slot, serving(&tailscale, port, &shutdown), router)
        .await
        .unwrap_err();

    assert!(error.contains("could not open"), "{error}");
    assert_eq!(logged(&dir), "", "Serve must not change");
    assert!(slot.is_none());
}

#[tokio::test]
async fn a_refused_serve_closes_the_listener_it_opened() {
    let (_stop, shutdown) = watch::channel(false);
    let (dir, tailscale) = fake(r#"{"BackendState":"NeedsLogin"}"#, "{}");
    let listening = Listening::default();
    let port = free_port();
    let mut slot = listening.slot().await;

    let error = switch_on(&mut slot, serving(&tailscale, port, &shutdown), router).await;

    assert!(error.is_err());
    assert_eq!(logged(&dir), "");
    assert!(slot.is_none());
    assert!(refused(port).await, "the listener is still open");
}

#[tokio::test]
async fn settle_follows_what_tailscale_says() {
    let (_stop, shutdown) = watch::channel(false);
    let port = free_port();
    let fronted = format!(
        r#"{{"Web":{{"box.tail1.ts.net:443":{{"Handlers":{{"/":{{"Proxy":"http://127.0.0.1:{port}"}}}}}}}}}}"#
    );
    let (dir, tailscale) = fake(RUNNING, &fronted);
    let listening = Listening::default();
    let mut slot = listening.slot().await;

    let on = settle(&mut slot, serving(&tailscale, port, &shutdown), router).await;
    assert_eq!(on.phase, Phase::On);
    assert!(status_line(port, "/hi").await.contains("200"));

    std::fs::write(dir.path().join("serve.json"), "{}").unwrap();

    let off = settle(&mut slot, serving(&tailscale, port, &shutdown), router).await;
    assert_eq!(off.phase, Phase::Off);
    assert!(refused(port).await, "the listener is still open");
}
