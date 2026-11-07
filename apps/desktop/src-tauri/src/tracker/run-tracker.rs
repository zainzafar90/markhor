use std::sync::Arc;
use std::time::Duration;

use reqwest::Client;
use tokio::sync::{Notify, watch};
use tokio::time::sleep;

use crate::tracker::counts::Counts;
use crate::tracker::follow::{Lost, follow};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TrackerInput {
    pub origin: Option<String>,
    pub token: Option<String>,
    /* the page said it has no token */
    pub token_missing: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrackerUpdate {
    Live(Counts),
    Offline,
    TokenNeeded,
    /* latest available release tag */
    Update(Option<String>),
}

pub type Publish = Arc<dyn Fn(TrackerUpdate) + Send + Sync>;

#[derive(Clone)]
pub struct Tracker {
    input: watch::Sender<TrackerInput>,
    wake: Arc<Notify>,
}

/* under 1 s first, capped at 10 s */
pub fn backoff(attempt: u32) -> Duration {
    Duration::from_millis(500u64.saturating_mul(1 << attempt.min(5)).min(10_000))
}

impl Tracker {
    pub fn start(client: Client, publish: Publish) -> Self {
        let (input, receiver) = watch::channel(TrackerInput::default());
        let wake = Arc::new(Notify::new());

        tauri::async_runtime::spawn(run(client, receiver, wake.clone(), publish));
        Self { input, wake }
    }

    pub fn set(&self, change: impl FnOnce(&mut TrackerInput) -> bool) {
        self.input.send_if_modified(change);
    }

    pub fn wake(&self) {
        self.wake.notify_one();
    }
}

async fn run(
    client: Client,
    mut input: watch::Receiver<TrackerInput>,
    wake: Arc<Notify>,
    publish: Publish,
) {
    let mut attempt = 0;

    loop {
        let current = input.borrow_and_update().clone();
        let (Some(origin), Some(token)) = (current.origin.clone(), current.token) else {
            if current.origin.is_some() && current.token_missing {
                publish(TrackerUpdate::TokenNeeded);
            }

            if input.changed().await.is_err() {
                return;
            }

            continue;
        };
        let lost = tokio::select! {
            lost = follow(&client, &origin, &token, &publish) => lost,
            changed = input.changed() => match changed {
                Ok(()) => { attempt = 0; continue; }
                Err(_) => return,
            },
            () = wake.notified() => { attempt = 0; continue; }
        };

        if matches!(lost, Lost::Unauthorized) {
            publish(TrackerUpdate::TokenNeeded);
            log::warn!("{origin} rejected the token; waiting for a new one");
            tokio::select! {
                changed = input.changed() => if changed.is_err() { return },
                () = wake.notified() => {}
            }
            attempt = 0;
            continue;
        }

        publish(TrackerUpdate::Offline);

        if matches!(lost, Lost::After) {
            attempt = 0;
        }

        let delay = backoff(attempt);

        attempt += 1;
        tokio::select! {
            () = sleep(delay) => {}
            _ = input.changed() => { attempt = 0; }
            () = wake.notified() => { attempt = 0; }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backoff_starts_under_a_second_and_caps_at_ten() {
        assert_eq!(backoff(0), Duration::from_millis(500));
        assert_eq!(backoff(1), Duration::from_secs(1));
        assert_eq!(backoff(9), Duration::from_secs(10));
    }
}
