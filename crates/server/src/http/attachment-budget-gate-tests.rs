use axum::Extension;
use axum::Router;
use axum::body::Bytes;
use axum::handler::Handler;
use axum::middleware::from_fn_with_state;
use axum::routing::put;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use super::*;
use crate::attachment::budget::Reserved;

const TOTAL: u32 = 100;

async fn ok_length(Extension(_hold): Extension<Reserved>, body: Bytes) -> String {
    body.len().to_string()
}

/* idle and total are short; the budget holds one 100-byte upload */
async fn serve(idle: Duration, total: Duration) -> (std::net::SocketAddr, UploadBudget) {
    let budget = UploadBudget::with_limits(TOTAL, Duration::from_millis(50));
    let gate = UploadGate {
        idle,
        total,
        ..UploadGate::new(budget.clone(), EnvironmentId::new_v7())
    };
    let router = Router::new().route(
        "/up",
        put(ok_length.layer(from_fn_with_state(gate, reserve_upload))),
    );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    tokio::spawn(async move { axum::serve(listener, router).await });

    (addr, budget)
}

async fn open(addr: std::net::SocketAddr, declared: usize, sent: &[u8]) -> TcpStream {
    let head = format!(
        "PUT /up HTTP/1.1\r\nHost: x\r\nConnection: close\r\nContent-Length: {declared}\r\n\r\n"
    );
    let mut stream = TcpStream::connect(addr).await.unwrap();

    stream.write_all(head.as_bytes()).await.unwrap();
    stream.write_all(sent).await.unwrap();

    stream
}

async fn reply_of(mut stream: TcpStream) -> String {
    let mut reply = String::new();

    tokio::time::timeout(Duration::from_secs(5), stream.read_to_string(&mut reply))
        .await
        .expect("the server never answered")
        .unwrap();

    reply
}

#[tokio::test]
async fn a_silent_body_times_out_and_returns_its_bytes_without_the_client_closing() {
    let (addr, budget) = serve(Duration::from_millis(150), Duration::from_secs(5)).await;
    let stalled = open(addr, 100, b"half").await;

    tokio::time::sleep(Duration::from_millis(30)).await;
    assert!(budget.reserve(1).await.is_err(), "held while it waits");

    let reply = reply_of(stalled).await;

    assert!(reply.starts_with("HTTP/1.1 408"), "{reply}");
    assert!(
        budget.reserve(100).await.is_ok(),
        "the reservation outlived the timeout"
    );
}

#[tokio::test]
async fn a_slow_trickle_hits_the_total_deadline_even_though_it_is_never_idle() {
    let (addr, budget) = serve(Duration::from_secs(5), Duration::from_millis(300)).await;
    let mut trickle = open(addr, 100, b"").await;

    for _ in 0..5 {
        trickle.write_all(b"x").await.unwrap();
        tokio::time::sleep(Duration::from_millis(40)).await;
    }

    assert!(budget.reserve(1).await.is_err(), "held while it trickles");

    let reply = reply_of(trickle).await;

    assert!(reply.starts_with("HTTP/1.1 408"), "{reply}");
    assert!(
        budget.reserve(100).await.is_ok(),
        "the total deadline never released the reservation"
    );
}

#[tokio::test]
async fn a_whole_body_reaches_the_handler_with_its_reservation() {
    let (addr, budget) = serve(Duration::from_secs(5), Duration::from_secs(5)).await;
    let reply = reply_of(open(addr, 5, b"hello").await).await;

    assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
    assert!(reply.ends_with('5'), "{reply}");
    assert!(
        budget.reserve(100).await.is_ok(),
        "released after the reply"
    );
}

#[tokio::test]
async fn a_second_upload_over_the_budget_is_told_to_try_again() {
    let (addr, _budget) = serve(Duration::from_secs(5), Duration::from_secs(5)).await;
    let first = open(addr, 100, b"half").await;

    tokio::time::sleep(Duration::from_millis(30)).await;

    let reply = reply_of(open(addr, 10, b"").await).await;

    assert!(reply.starts_with("HTTP/1.1 429"), "{reply}");
    assert!(reply.contains("too many uploads in progress"), "{reply}");
    drop(first);
}

#[test]
fn the_declared_length_is_held_and_anything_else_is_held_at_the_chunk_cap() {
    let with_length = |value: &str| {
        let mut headers = HeaderMap::new();

        headers.insert(header::CONTENT_LENGTH, value.parse().unwrap());

        headers
    };
    let cap = MAX_CHUNK_BYTES as u32;

    assert_eq!(declared_bytes(&with_length("1000")), 1000);
    assert_eq!(declared_bytes(&with_length("0")), 1);
    assert_eq!(declared_bytes(&with_length("99999999999")), cap);
    assert_eq!(declared_bytes(&with_length("nope")), cap);
    assert_eq!(declared_bytes(&HeaderMap::new()), cap);
}
