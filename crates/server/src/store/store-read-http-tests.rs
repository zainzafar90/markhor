use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::{Router, routing::get};
use tokio::sync::{Notify, oneshot};

use crate::op_error::OpError;
use crate::store::handle::Store;

#[tokio::test]
async fn disconnecting_an_http_search_drops_and_interrupts_its_reader() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("find.sqlite3")).await.unwrap();
    let entered = Arc::new(Notify::new());
    let started = entered.clone();
    let (finished, completion) = oneshot::channel();
    let finished = Arc::new(Mutex::new(Some(finished)));
    let route = get(move || {
        let store = store.clone();
        let started = started.clone();
        let finished = finished.clone();

        async move {
            let _ = store.read(move |conn| {
                started.notify_one();

                let result = conn.query_row(
                    "WITH RECURSIVE n(x) AS (VALUES(0) UNION ALL SELECT x + 1 FROM n WHERE x < 30000000) SELECT sum(x) FROM n",
                    [], |row| row.get::<_, i64>(0),
                );

                if let Some(finished) = finished.lock().unwrap().take() {
                    let _ = finished.send(result.is_err());
                }

                result.map_err(OpError::from)
            }).await;

            "finished"
        }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        axum::serve(listener, Router::new().route("/find", route))
            .await
            .unwrap();
    });
    let request = tokio::spawn(async move {
        reqwest::Client::builder()
            .no_proxy()
            .build()
            .unwrap()
            .get(format!("http://{address}/find"))
            .send()
            .await
    });

    entered.notified().await;
    request.abort();
    let _ = request.await;
    let stopped = tokio::time::timeout(Duration::from_millis(500), completion).await;

    server.abort();
    let _ = server.await;

    assert!(stopped.unwrap().unwrap());
}
