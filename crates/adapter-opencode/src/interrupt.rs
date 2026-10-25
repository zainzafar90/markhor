use tokio::time::Instant;

use crate::approval_api::SKIPPED;
use crate::approval_drive::{cancel, reply};
use crate::drive::Driver;

impl Driver {
    pub(crate) fn on_interrupt_signal(&mut self, sender_alive: bool) {
        if !sender_alive {
            self.interrupt_open = false;

            return;
        }

        if !*self.interrupt.borrow_and_update() {
            return;
        }

        self.facts.interrupted = true;
        self.steering.expire_hold();
        self.interrupt_deadline = Some(Instant::now() + self.timeouts.interrupt_grace);

        if self.prompt.is_none() {
            self.send_interrupt();
        }
    }

    /* never before the prompt is resolved */
    pub fn send_interrupt(&mut self) {
        if self.interrupt_sent {
            return;
        }

        self.interrupt_sent = true;

        let api = self.api.clone();
        let pending: Vec<(String, String)> = self.pending.drain().collect();
        let forms: Vec<(String, String)> = self
            .forms
            .drain()
            .map(|(id, form)| (id, form.session))
            .collect();

        /* pending asks are settled first */
        self.interrupt_task = Some(tokio::spawn(async move {
            for (form, session) in forms {
                cancel(&api, &session, &form, SKIPPED).await;
            }

            for (permission, session) in pending {
                reply(&api, &session, &permission, false).await;
            }

            let result = api.interrupt().await;

            match &result {
                Ok(interrupted) => tracing::debug!(interrupted, "opencode interrupt answered"),
                Err(error) => tracing::warn!(%error, "opencode interrupt failed"),
            }

            result
        }));
    }

    pub fn interrupt_native(&mut self) {
        if self.facts.prompt_accepted && !self.live.is_gone() {
            self.send_interrupt();
        }
    }
}
