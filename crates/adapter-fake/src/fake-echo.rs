use markhor_contract::adapter::TurnRequest;

use crate::fake_context::{FAKE_WINDOW, compact_first, compact_script, echo_fill};
use crate::fake_mixed::mixed_script;
use crate::fake_question::{QUESTION_DIRECTIVE, sample_questions};
use crate::fake_script::{APPROVAL_DIRECTIVE, HANG_DIRECTIVE, Script};
use crate::fake_stream::stream_script;
use crate::fake_todos::{TODOS_DIRECTIVE, todos_script};
use crate::fake_work::work_script;

impl Script {
    /* default when no script is queued */
    pub fn echo(request: &TurnRequest) -> Self {
        let started = Self::new().session().delay_ms(5);
        let started = match request.spawn.compact_first {
            true => compact_first(started, &request.text),
            false => started,
        };

        if request.text.contains(HANG_DIRECTIVE) {
            return started.text("working").hang();
        }

        if let Some(streamed) = stream_script(started.clone(), &request.text) {
            return streamed;
        }

        if let Some(worked) = work_script(started.clone(), &request.text) {
            return worked;
        }

        if let Some(mixed) = mixed_script(started.clone(), &request.text) {
            return mixed;
        }

        if request.text.contains(TODOS_DIRECTIVE) {
            return todos_script(started);
        }

        if request.text.contains(APPROVAL_DIRECTIVE) {
            let allow = Self::new().text("allowed").completed();
            let deny = Self::new().text("denied").completed();

            return started.approval(
                ["ask-1", "Bash", "touch markhor-approval-test"],
                allow,
                deny,
            );
        }

        if request.text.contains(QUESTION_DIRECTIVE) {
            return started.question("ask-1", sample_questions()).completed();
        }

        if request.compacts() {
            return compact_script(started);
        }

        started
            .text(&format!("Echo: {}", request.text))
            .usage(1, 1)
            .context(echo_fill(&request.text), Some(FAKE_WINDOW))
            .completed()
    }
}
