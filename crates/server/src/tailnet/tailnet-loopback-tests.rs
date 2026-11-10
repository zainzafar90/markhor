use std::net::SocketAddr;
use std::time::Duration;

use axum::Router;
use axum::extract::ConnectInfo;
use axum::routing::get;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::watch;

use super::tests::{RUNNING, fake, logged};
use crate::tailnet::cli::Tailscale;
use crate::tailnet::loopback::{Listening, open};
use crate::tailnet::state::Phase;
use crate::tailnet::switch::{Serving, settle, switch_off, switch_on};

/* a probe socket could leak into children */
pub(super) fn free_port() -> u16 {
    static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let step = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

    (20_000 + (std::process::id() % 200 * 100 + step) % 20_000) as u16
}

/* a tailnet bind, never bound in tests */
pub(super) fn tailnet_listen(port: u16) -> SocketAddr {
    SocketAddr::from(([100, 64, 0, 9], port))
}

pub(super) fn loopback(port: u16) -> SocketAddr {
    SocketAddr::from(([127, 0, 0, 1], port))
}

pub(super) fn router() -> Router {
    Router::new().route("/hi", get(|| async { "hi" })).route(
        "/peer",
        get(|ConnectInfo(peer): ConnectInfo<SocketAddr>| async move { peer.to_string() }),
    )
}

pub(super) fn serving<'a>(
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

pub(super) async fn status_line(port: u16, path: &str) -> String {
    let mut stream = TcpStream::connect(loopback(port)).await.unwrap();
    let head = format!(
        "GET {path} HTTP/1.1\r\nHost: x\r\nX-Forwarded-For: 127.0.0.1\r\nTailscale-User-Login: owner@x\r\nConnection: close\r\n\r\n"
    );
    let mut reply = String::new();

    stream.write_all(head.as_bytes()).await.unwrap();
    tokio::time::timeout(Duration::from_secs(5), stream.read_to_string(&mut reply))
        .await
        .expect("the listener never answered")
        .unwrap();

    reply.lines().next().unwrap_or_default().to_owned()
}

pub(super) async fn refused(port: u16) -> bool {
    for _ in 0..40 {
        if TcpStream::connect(loopback(port)).await.is_err() {
            return true;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    false
}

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
