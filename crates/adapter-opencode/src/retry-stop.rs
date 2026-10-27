use tokio::time::timeout;
use zenro_contract::adapter::TurnEndStatus;

use crate::bus::Native;
use crate::drive::Driver;
use crate::ending::{TurnEnd, native_end};
use crate::interrupt::CHILD_STOP;

impl Driver {
    pub async fn stop_retrying(&mut self, native: Native) -> TurnEnd {
        let end = native_end(native, self.facts.interrupted);

        if self.cancellation_confirmed(false).await {
            return end;
        }

        unconfirmed(end)
    }

    /* a stop is only Interrupted once OpenCode took it */
    pub async fn interrupted_end(&mut self) -> TurnEnd {
        if self.cancellation_confirmed(false).await {
            return TurnEnd::new(TurnEndStatus::Interrupted, None);
        }

        unconfirmed_stop()
    }

    /* a stop's end, whichever way the turn ended: Interrupted needs proof */
    pub async fn stop_confirmed(&mut self, end: TurnEnd, ended: bool) -> TurnEnd {
        if !self.facts.interrupted || self.cancellation_confirmed(ended).await {
            return end;
        }

        unconfirmed_stop()
    }

    /* true: nothing of this turn runs natively, or OpenCode said it stopped */
    pub async fn cancellation_confirmed(&mut self, ended: bool) -> bool {
        self.resolve_prompt().await;

        if !self.facts.prompt_accepted || self.live.is_gone() {
            return true;
        }

        self.send_interrupt();

        let Some(mut task) = self.interrupt_task.take() else {
            return false;
        };

        let bound = self.timeouts.interrupt_grace + CHILD_STOP;

        match timeout(bound, &mut task).await {
            Ok(Ok(Ok(stopped))) => (stopped.parent || ended) && stopped.children,
            Err(_) => {
                task.abort();
                let _ = task.await;

                false
            }
            _ => false,
        }
    }
}

fn unconfirmed_stop() -> TurnEnd {
    TurnEnd::new(
        TurnEndStatus::Unknown,
        Some("OpenCode did not confirm the stop".to_owned()),
    )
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
