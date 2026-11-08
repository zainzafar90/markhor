use std::time::{Duration, Instant};

use markhor_contract::adapter::AdapterEvent;
use serde_json::json;

use crate::fake_opencode::{collect, ended, fake_with, fast_timeouts, wait_for_text};

const SLOW: u64 = 3;

#[tokio::test]
async fn a_slow_mcp_reply_does_not_delay_output_or_interrupt() {
    let fake = fake_with(
        "interrupt-turn",
        json!({ "mcp_delay": SLOW, "mcp_data": [] }),
    );
    let started = Instant::now();

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    wait_for_text(&mut handle).await;
    assert!(started.elapsed() < Duration::from_secs(SLOW));

    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert!(started.elapsed() < Duration::from_secs(SLOW));
    assert!(matches!(ended(&events), AdapterEvent::Ended { .. }));
}
