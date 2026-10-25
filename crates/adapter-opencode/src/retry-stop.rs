use tokio::time::timeout;
use zenro_contract::adapter::TurnEndStatus;

use crate::bus::Native;
use crate::drive::Driver;
use crate::ending::{TurnEnd, native_end};

impl Driver {
    pub async fn stop_retrying(&mut self, native: Native) -> TurnEnd {
        self.resolve_prompt().await;

        let end = native_end(native, self.facts.interrupted);

        if !self.facts.prompt_accepted || self.live.is_gone() {
            return end;
        }

        self.send_interrupt();

        let Some(mut task) = self.interrupt_task.take() else {
            return unconfirmed(end);
        };

        match timeout(self.timeouts.interrupt_grace, &mut task).await {
            Ok(Ok(Ok(true))) => end,
            Err(_) => {
                task.abort();
                let _ = task.await;

                unconfirmed(end)
            }
            _ => unconfirmed(end),
        }
    }
}

fn unconfirmed(end: TurnEnd) -> TurnEnd {
    let failure = end.error.unwrap_or_else(|| "OpenCode kept retrying".into());

    TurnEnd::new(
        TurnEndStatus::Unknown,
        Some(format!(
            "{failure}; native cancellation could not be confirmed"
        )),
    )
}
