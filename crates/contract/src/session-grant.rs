use std::time::Duration;

use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;
use tokio::time::timeout;

use crate::adapter_event::AdapterEvent;

/* announces only after the native write */
pub fn announce_session_grant(
    written: oneshot::Receiver<bool>,
    events: mpsc::Sender<AdapterEvent>,
    native_id: String,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        if !matches!(written.await, Ok(true)) {
            tracing::warn!(%native_id, "session grant not written; it stays a plain allow");

            return;
        }

        if events
            .send(AdapterEvent::ApprovalSessionGranted { native_id })
            .await
            .is_err()
        {
            tracing::debug!("session grant written after the consumer left");
        }
    })
}

/* settled before Ended, which stops the reader */
#[derive(Default)]
pub struct GrantNotices(Vec<JoinHandle<()>>);

impl GrantNotices {
    pub fn announce(
        &mut self,
        written: oneshot::Receiver<bool>,
        events: mpsc::Sender<AdapterEvent>,
        native_id: String,
    ) {
        self.0.retain(|notice| !notice.is_finished());
        self.0
            .push(announce_session_grant(written, events, native_id));
    }

    pub async fn settle(&mut self, limit: Duration) {
        for notice in self.0.drain(..) {
            if timeout(limit, notice).await.is_err() {
                tracing::warn!("session grant notice still pending at the turn end");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_written_reply_announces_the_grant() {
        let (done, written) = oneshot::channel();
        let (events, mut seen) = mpsc::channel(1);

        announce_session_grant(written, events, "a1".to_owned());
        done.send(true).unwrap();

        assert_eq!(
            seen.recv().await,
            Some(AdapterEvent::ApprovalSessionGranted {
                native_id: "a1".to_owned()
            })
        );
    }

    #[tokio::test]
    async fn a_failed_or_lost_write_announces_nothing() {
        for outcome in [Some(false), None] {
            let (done, written) = oneshot::channel();
            let (events, mut seen) = mpsc::channel(1);

            announce_session_grant(written, events, "a1".to_owned());

            if let Some(ok) = outcome {
                done.send(ok).unwrap();
            } else {
                drop(done);
            }

            assert_eq!(seen.recv().await, None);
        }
    }

    #[tokio::test]
    async fn a_settled_notice_arrives_before_ended() {
        use crate::adapter::TurnEndStatus;

        let (done, written) = oneshot::channel();
        let (events, mut seen) = mpsc::channel(4);
        let mut notices = GrantNotices::default();

        notices.announce(written, events.clone(), "a1".to_owned());
        tokio::spawn(async move {
            tokio::task::yield_now().await;
            done.send(true).unwrap();
        });
        notices.settle(Duration::from_secs(5)).await;
        events
            .send(AdapterEvent::Ended {
                status: TurnEndStatus::Completed,
                error: None,
            })
            .await
            .unwrap();

        assert!(matches!(
            seen.recv().await,
            Some(AdapterEvent::ApprovalSessionGranted { .. })
        ));
        assert!(matches!(
            seen.recv().await,
            Some(AdapterEvent::Ended { .. })
        ));
    }

    #[tokio::test]
    async fn settle_gives_up_on_a_write_that_never_lands() {
        let (_done, written) = oneshot::channel();
        let (events, _seen) = mpsc::channel(1);
        let mut notices = GrantNotices::default();

        notices.announce(written, events, "a1".to_owned());
        notices.settle(Duration::from_millis(20)).await;
    }
}
