use std::fmt::Debug;
use std::time::Duration;

use tokio::sync::watch;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};

pub struct GateSignal(watch::Sender<u8>);

struct Message(String);

impl Visit for Message {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        if field.name() == "message" {
            self.0 = format!("{value:?}");
        }
    }
}

impl Subscriber for GateSignal {
    fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _span: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _span: &Id, _values: &Record<'_>) {}

    fn record_follows_from(&self, _span: &Id, _follows: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let mut message = Message(String::new());

        event.record(&mut message);

        let bit = match message.0.as_str() {
            "an unsupported opencode question stays open" => 1,
            "opencode steer held for unsettled asks" => 2,
            _ => return,
        };

        self.0.send_modify(|seen| *seen |= bit);
    }

    fn enter(&self, _span: &Id) {}

    fn exit(&self, _span: &Id) {}
}

pub fn observe_gate() -> (GateSignal, watch::Receiver<u8>) {
    let (signal, observed) = watch::channel(0);

    (GateSignal(signal), observed)
}

pub async fn wait_for_held_steer(observed: &mut watch::Receiver<u8>) {
    tokio::time::timeout(
        Duration::from_secs(60),
        observed.wait_for(|seen| *seen == 3),
    )
    .await
    .expect("cancellation failure and the gate's hold decision were not both observed")
    .expect("gate observer closed");
}

#[tokio::test]
async fn gate_observer_waits_for_both_cancellation_failure_and_the_hold_decision() {
    let (observer, mut observed) = observe_gate();
    let _trace = tracing::subscriber::set_default(observer);

    tracing::warn!("an unsupported opencode question stays open");

    assert_eq!(*observed.borrow(), 1);

    {
        let waiting = wait_for_held_steer(&mut observed);
        let mut waiting = std::pin::pin!(waiting);

        assert!(
            std::future::poll_fn(|cx| std::task::Poll::Ready(waiting.as_mut().poll(cx)))
                .await
                .is_pending()
        );
    }

    tracing::debug!("opencode steer held for unsettled asks");
    wait_for_held_steer(&mut observed).await;

    assert_eq!(*observed.borrow(), 3);
}
