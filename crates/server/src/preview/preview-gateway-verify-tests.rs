use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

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

/* serves two requests per connection, then closes it */
async fn keep_alive_upstream(accepted: Arc<AtomicUsize>) -> Upstream {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            accepted.fetch_add(1, Ordering::SeqCst);

            tokio::spawn(async move {
                let reply = "HTTP/1.1 200 OK\r\ncontent-length: 1\r\n\r\nx";
                let mut chunk = [0; 4096];

                for _ in 0..2 {
                    if socket.read(&mut chunk).await.unwrap_or(0) == 0 {
                        return;
                    }

                    let _ = socket.write_all(reply.as_bytes()).await;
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
    let up = keep_alive_upstream(accepted.clone()).await;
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
