use std::sync::{Arc, Weak};
use std::time::Duration;

use serde_json::json;
use tokio::sync::watch;
use tokio::time::timeout;

use super::{listed_busy, stop_when_idle};
use crate::server_lease::Usage;

#[tokio::test]
async fn a_replaced_servers_idle_timer_ends_at_once() {
    let (exited, watched) = watch::channel(false);
    let usage = Arc::new(Usage::default());
    let idle = Duration::from_secs(600);
    let timer = tokio::spawn(stop_when_idle(Weak::new(), usage, idle, watched));

    exited.send_replace(true);

    assert!(timeout(Duration::from_secs(2), timer).await.is_ok());
}

#[test]
fn only_sessions_listed_as_idle_are_not_native_work() {
    let busy = json!({"data": {"ses_a": {"type": "idle"}, "ses_b": {"type": "retry"}}});
    let idle = json!({"data": {"ses_a": {"type": "idle"}}});

    assert_eq!(listed_busy(&busy), Ok(true));
    assert_eq!(listed_busy(&idle), Ok(false));
    assert_eq!(listed_busy(&json!({})), Ok(false));
    assert!(listed_busy(&json!({"data": []})).is_err());
}
