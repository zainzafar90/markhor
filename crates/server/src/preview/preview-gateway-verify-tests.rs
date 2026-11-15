use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::test_raw::*;
use super::test_rig::*;
use crate::preview::listener_check::{Rows, system_reader};
use crate::preview::slot::Limits;

static UNREADABLE: AtomicBool = AtomicBool::new(false);

fn flaky_reader(pids: Vec<u32>) -> Rows {
    match UNREADABLE.load(Ordering::SeqCst) {
        true => Box::pin(async { None }),
        false => system_reader(pids),
    }
}

#[tokio::test]
async fn an_unreadable_listener_table_refuses_a_new_connection_until_it_reads_again() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let rig = Rig::reading(Limits::default(), flaky_reader);
    let slot = rig.open(&up).await;
    let cookie = rig.sign_in(&slot, None, "/").await;
    let status = || async {
        raw(slot.gateway_port, &get("/", Some(&cookie)))
            .await
            .status
    };

    UNREADABLE.store(true, Ordering::SeqCst);

    assert_eq!(status().await, 503);
    assert!(up.heads().is_empty());

    UNREADABLE.store(false, Ordering::SeqCst);

    assert_eq!(status().await, 200);
}

static READS: AtomicUsize = AtomicUsize::new(0);

fn counting_reader(pids: Vec<u32>) -> Rows {
    READS.fetch_add(1, Ordering::SeqCst);

    system_reader(pids)
}

/* real servers announce the close they make */
fn reply(last: bool) -> &'static str {
    match last {
        true => "HTTP/1.1 200 OK\r\nconnection: close\r\ncontent-length: 1\r\n\r\nx",
        false => "HTTP/1.1 200 OK\r\ncontent-length: 1\r\n\r\nx",
    }
}

/* serves `requests` per connection, closes; counts closures seen */
async fn keep_alive_upstream(
    accepted: Arc<AtomicUsize>,
    ended: Arc<AtomicUsize>,
    requests: usize,
) -> Upstream {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            accepted.fetch_add(1, Ordering::SeqCst);

            let ended = ended.clone();

            tokio::spawn(async move {
                let mut chunk = [0; 4096];

                for served in 1..=requests {
                    if socket.read(&mut chunk).await.unwrap_or(0) == 0 {
                        ended.fetch_add(1, Ordering::SeqCst);

                        return;
                    }

                    let _ = socket.write_all(reply(served == requests).as_bytes()).await;
                }
            });
        }
    });

    Upstream {
        addr,
        seen: Arc::default(),
        task,
    }
}

#[tokio::test]
async fn a_verified_connection_is_reused_and_a_new_one_is_verified_again() {
    let accepted = Arc::new(AtomicUsize::new(0));
    let up = keep_alive_upstream(accepted.clone(), Arc::default(), 2).await;
    let rig = Rig::reading(Limits::default(), counting_reader);
    let slot = rig.open(&up).await;
    let cookie = rig.sign_in(&slot, None, "/").await;
    let status = || async {
        raw(slot.gateway_port, &get("/", Some(&cookie)))
            .await
            .status
    };

    READS.store(0, Ordering::SeqCst);

    assert_eq!(status().await, 200);
    assert_eq!(status().await, 200);
    assert_eq!(
        accepted.load(Ordering::SeqCst),
        1,
        "one upstream connection"
    );
    assert_eq!(READS.load(Ordering::SeqCst), 1, "read once for it");

    /* the upstream closed that connection after two requests */
    assert_eq!(status().await, 200);
    assert_eq!(accepted.load(Ordering::SeqCst), 2);
    assert_eq!(
        READS.load(Ordering::SeqCst),
        2,
        "read again for the new one"
    );
}

#[tokio::test]
async fn an_unused_upstream_connection_is_closed_on_a_timer() {
    let (accepted, ended) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let up = keep_alive_upstream(accepted.clone(), ended.clone(), 100).await;
    let limits = Limits {
        pool_idle: Duration::from_millis(150),
        ..Limits::default()
    };
    let rig = Rig::with(limits);
    let slot = rig.open(&up).await;
    let cookie = rig.sign_in(&slot, None, "/").await;

    assert_eq!(
        raw(slot.gateway_port, &get("/", Some(&cookie)))
            .await
            .status,
        200
    );
    assert_eq!(accepted.load(Ordering::SeqCst), 1);

    /* no further request arrives to prune it */
    tokio::time::sleep(Duration::from_secs(1)).await;

    assert_eq!(
        ended.load(Ordering::SeqCst),
        1,
        "the idle socket stayed open"
    );
}
