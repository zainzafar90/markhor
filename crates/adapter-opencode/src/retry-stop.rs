use markhor_contract::adapter::TurnEndStatus;
use tokio::time::timeout;

use crate::bus::Native;
use crate::drive::Driver;
use crate::ending::{TurnEnd, native_end};
use crate::interrupt::CHILD_STOP;

impl Driver {
    pub async fn stop_retrying(&mut self, native: Native) -> TurnEnd {
        let end = native_end(native, self.facts.interrupted);

        self.confirm_or(false, end, unconfirmed).await
    }

    /* a stop is only Interrupted once OpenCode took it */
    pub async fn interrupted_end(&mut self) -> TurnEnd {
        let interrupted = TurnEnd::new(TurnEndStatus::Interrupted, None);

        self.confirm_or(false, interrupted, unconfirmed_stop).await
    }

    /* a stop's end, whichever way the turn ended: Interrupted needs proof */
    pub async fn stop_confirmed(&mut self, end: TurnEnd, ended: bool) -> TurnEnd {
        if !self.facts.interrupted {
            return end;
        }

        self.confirm_or(ended, end, unconfirmed_stop).await
    }

    /* `end` stands only once the stop is confirmed */
    async fn confirm_or(
        &mut self,
        ended: bool,
        end: TurnEnd,
        otherwise: fn(TurnEnd) -> TurnEnd,
    ) -> TurnEnd {
        match self.cancellation_confirmed(ended).await {
            true => end,
            false => otherwise(end),
        }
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

fn unconfirmed_stop(_: TurnEnd) -> TurnEnd {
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
