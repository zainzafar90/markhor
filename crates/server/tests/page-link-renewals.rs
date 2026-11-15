#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::io::Write;
use std::sync::{Arc, Mutex};

use serde_json::json;

use support::pages::{content, fetch, mint, page_rig, page_url};

#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);

        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Captured {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned()
    }
}

/* one binary, so this subscriber owns the process */
fn capture_logs() -> Captured {
    let captured = Captured::default();
    let writer = captured.clone();

    tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .init();

    captured
}

#[tokio::test]
async fn renewals_spend_their_own_bucket_and_no_log_holds_a_link_id() {
    let logs = capture_logs();
    let rig = page_rig().await;
    let url = page_url(&rig, "index.html").await;
    let id = url.trim_start_matches("/page/").to_owned();
    let renew = format!("/v1/pages/{id}/renew");
    let unknown = "0123456789abcdef0123456789abcdef";

    assert_eq!(rig.anonymous.post(&renew, &json!({})).await.status, 401);

    let mut last = 0;

    for _ in 0..130 {
        last = rig.client.post(&renew, &json!({})).await.status;
    }

    assert_eq!(last, 429);
    assert_eq!(mint(&rig.client, rig.chat, "index.html").await.status, 200);
    assert_eq!(
        fetch(&rig.anonymous, "GET", &format!("/page/{unknown}"))
            .await
            .status,
        404
    );
    assert_eq!(
        content(&rig.anonymous, &format!("/page/{unknown}"))
            .await
            .status,
        404
    );
    assert_eq!(content(&rig.anonymous, &url).await.status, 200);

    let text = logs.text();

    assert!(
        text.contains("rejected request without a valid token"),
        "{text}"
    );
    assert!(text.contains("rate limited a mutation"), "{text}");
    assert!(text.contains("path=/pages/{id}/renew"), "{text}");
    assert!(!text.contains(&id), "{text}");
    assert!(!text.contains(unknown), "{text}");
}
