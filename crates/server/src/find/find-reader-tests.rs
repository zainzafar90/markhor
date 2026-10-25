use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use tokio::sync::{Notify, oneshot};

use crate::op_error::OpError;
use crate::store::handle::Store;

const LONG_READ: &str = "WITH RECURSIVE n(x) AS (
    VALUES(0) UNION ALL SELECT x + 1 FROM n WHERE x < 30000000
) SELECT sum(x) FROM n";

#[tokio::test]
async fn abandoning_a_find_reader_stops_sqlite_before_reusing_its_connection() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("find.sqlite3")).await.unwrap();
    let worker = store.clone();
    let entered = Arc::new(Notify::new());
    let started = entered.clone();
    let (finished, completion) = oneshot::channel();
    let task = tokio::spawn(async move {
        worker
            .read(move |conn| {
                started.notify_one();

                let result = conn.query_row(LONG_READ, [], |row| row.get::<_, i64>(0));

                let _ = finished.send(result.is_err());

                result.map_err(OpError::from)
            })
            .await
    });

    entered.notified().await;
    task.abort();
    let _ = task.await;

    assert!(
        tokio::time::timeout(Duration::from_millis(500), completion)
            .await
            .unwrap()
            .unwrap()
    );
    assert_eq!(
        store
            .read(|conn| Ok(conn.query_row("SELECT 7", [], |row| row.get::<_, i64>(0))?))
            .await
            .unwrap(),
        7
    );
}

#[tokio::test]
async fn concurrent_find_reads_cannot_open_more_than_the_reader_budget() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("find.sqlite3")).await.unwrap();
    let active = Arc::new(AtomicUsize::new(0));
    let peak = Arc::new(AtomicUsize::new(0));
    let mut releases = Vec::new();
    let mut tasks = Vec::new();

    for _ in 0..8 {
        let worker = store.clone();
        let active = active.clone();
        let peak = peak.clone();
        let (release, wait) = std::sync::mpsc::channel();

        releases.push(release);
        tasks.push(tokio::spawn(async move {
            worker
                .read(move |_| {
                    let count = active.fetch_add(1, Ordering::SeqCst) + 1;

                    peak.fetch_max(count, Ordering::SeqCst);
                    let _ = wait.recv_timeout(Duration::from_secs(2));
                    active.fetch_sub(1, Ordering::SeqCst);

                    Ok(())
                })
                .await
        }));
    }

    tokio::time::sleep(Duration::from_millis(100)).await;
    let observed = peak.load(Ordering::SeqCst);

    for release in releases {
        let _ = release.send(());
    }

    for task in tasks {
        task.await.unwrap().unwrap();
    }

    assert!(
        (1..=4).contains(&observed),
        "peak concurrent readers: {observed}"
    );
}

#[tokio::test]
async fn expiring_a_find_read_interrupts_work_instead_of_abandoning_it() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("find.sqlite3")).await.unwrap();
    let (finished, completion) = oneshot::channel();
    let result = store.read(move |conn| {
        let result = conn.query_row(
            "WITH RECURSIVE n(x) AS (VALUES(0) UNION ALL SELECT x + 1 FROM n WHERE x < 1000000000) SELECT sum(x) FROM n",
            [], |row| row.get::<_, i64>(0),
        );

        let _ = finished.send(result.is_err());

        result.map_err(OpError::from)
    }).await;

    assert!(result.is_err());
    assert!(
        tokio::time::timeout(Duration::from_millis(500), completion)
            .await
            .unwrap()
            .unwrap()
    );
    assert_eq!(
        store
            .read(|conn| Ok(conn.query_row("SELECT 7", [], |row| row.get::<_, i64>(0))?))
            .await
            .unwrap(),
        7
    );
}
