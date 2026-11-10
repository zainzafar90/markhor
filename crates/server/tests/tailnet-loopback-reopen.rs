#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::net::SocketAddr;

use axum::Router;
use axum::routing::get;
use markhor_server::tailnet::fd_gate;
use markhor_server::tailnet::loopback::{Listening, close, open};
use tokio::sync::watch;

/* own process: no foreign spawns */
fn free_port() -> u16 {
    let probe = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();

    probe.local_addr().unwrap().port()
}

#[tokio::test]
async fn close_then_open_on_the_same_address_never_collides() {
    let (_stop, shutdown) = watch::channel(false);
    let listening = Listening::default();
    let port = free_port();
    let listen = SocketAddr::from(([100, 64, 0, 9], port));
    let loopback = SocketAddr::from(([127, 0, 0, 1], port));
    let mut slot = listening.slot().await;

    for round in 0..50 {
        let router = || Router::new().route("/hi", get(|| async { "hi" }));
        let opened = open(&mut slot, listen, router, shutdown.clone()).await;

        assert_eq!(opened, Ok(true), "round {round}");
        close(&mut slot).await;
        assert!(
            fd_gate::bind(loopback).is_ok(),
            "round {round}: socket not released"
        );
    }
}
