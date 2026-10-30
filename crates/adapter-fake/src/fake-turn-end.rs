use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};

use crate::fake_turn::Turn;

impl Turn {
    /* parks before the end reaches the server */
    pub async fn park_if_completed(&mut self, event: &AdapterEvent) {
        let completed = matches!(
            event,
            AdapterEvent::Ended {
                status: TurnEndStatus::Completed,
                ..
            }
        );

        if !completed {
            return;
        }

        if let Some(park) = self.park.take() {
            park.park(self.child.take());

            let _ = self.events.send(AdapterEvent::Parked).await;
        }
    }

    /* mirrors the adapter rule for a process exit */
    pub async fn exit_without_ended(&mut self) {
        if self.sent_output {
            self.end(TurnEndStatus::Failed, Some("agent exited mid-turn"))
                .await;
        } else {
            self.end(
                TurnEndStatus::Unknown,
                Some("agent exited before any output"),
            )
            .await;
        }
    }

    pub async fn end(&mut self, status: TurnEndStatus, error: Option<&str>) {
        let event = AdapterEvent::Ended {
            status,
            error: error.map(str::to_owned),
        };

        let _ = self.events.send(event).await;
    }
}
