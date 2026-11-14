use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use tokio::sync::mpsc;

use crate::ending::TurnEnd;

pub(crate) async fn send_end(events: &mpsc::Sender<AdapterEvent>, end: TurnEnd) {
    for event in end.into_events() {
        if !send(events, event).await {
            return;
        }
    }
}

pub(crate) fn adapter_gone() -> TurnEnd {
    TurnEnd::new(
        TurnEndStatus::Interrupted,
        Some("adapter shut down".to_owned()),
    )
}

pub(crate) async fn send(events: &mpsc::Sender<AdapterEvent>, event: AdapterEvent) -> bool {
    let sent = events.send(event).await.is_ok();

    if !sent {
        tracing::debug!("opencode turn event after its receiver closed");
    }

    sent
}
