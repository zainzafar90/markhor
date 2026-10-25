use tokio::time::Instant;
use zenro_contract::adapter::QuestionAnswer;

use crate::api::SessionApi;
use crate::approval_api::{NO_QUESTIONS, SKIPPED};
use crate::approval_drive::cancel;
use crate::drive::Driver;
use crate::form::PendingForm;
use crate::form_answer::reply_body;

impl Driver {
    /* pauses the silence watchdog */
    pub(crate) fn waiting(&self) -> bool {
        !self.pending.is_empty() || !self.forms.is_empty()
    }

    pub(crate) fn watchdog_armed(&self) -> bool {
        !self.facts.interrupted && !self.waiting() && !self.normalizer.tool_running()
    }

    pub(crate) fn on_answer(&mut self, answer: Option<QuestionAnswer>) {
        let Some(answer) = answer else {
            self.answers = None;

            return;
        };

        let Some(form) = self.forms.remove(&answer.native_id) else {
            tracing::warn!(
                native_id = %format!("{:.40}", answer.native_id),
                "answer for no pending opencode form"
            );

            return;
        };

        /* the watchdog restarts after an answer */
        self.last_activity = Instant::now();

        let api = self.api.clone();

        tokio::spawn(async move {
            submit(&api, &answer, &form).await;
        });
    }
}

async fn submit(api: &SessionApi, answer: &QuestionAnswer, form: &PendingForm) {
    let id = &answer.native_id;

    if answer.skipped {
        return cancel(api, &form.session, id, SKIPPED).await;
    }

    let replied = match reply_body(&form.fields, &answer.answers) {
        Ok(body) => api.reply_form(&form.session, id, &body).await,
        Err(error) => Err(error),
    };

    /* a stuck form blocks the agent */
    if let Err(error) = replied {
        tracing::warn!(%error, "could not answer an opencode form; cancelling it");
        cancel(api, &form.session, id, NO_QUESTIONS).await;
    }
}
