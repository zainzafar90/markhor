use crate::drive::Driver;
use crate::ending::{TurnEnd, end_without_result};

impl Driver {
    /* a stop needs OpenCode's word; dead server proves */
    pub async fn lost_end(&mut self, reason: Option<String>) -> TurnEnd {
        self.resolve_prompt().await;

        if !self.facts.interrupted {
            self.interrupt_native();
        }

        let end = end_without_result(self.facts, reason);
        let mut end = self.stop_confirmed(end, false).await;

        if self.live.is_gone() {
            end.error = end.error.map(|error| self.live.diagnostics.explain(&error));
        }

        end
    }
}
