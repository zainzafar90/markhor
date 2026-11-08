use markhor_contract::adapter::QuestionAnswer;
use tokio::time::Instant;

use crate::approval_api::{NO_QUESTIONS, SKIPPED};
use crate::approval_drive::cancel;
use crate::ask_replies::{Kind, Replied};
use crate::drive::Driver;
use crate::form::PendingForm;
use crate::form_answer::reply_body;
use crate::session_api::SessionApi;

impl Driver {
    /* pauses the watchdog while an ask is open */
    pub(crate) fn waiting(&self) -> bool {
        self.pending
            .keys()
            .chain(self.forms.keys())
            .any(|id| !self.unsettled.contains_key(id))
    }

    pub(crate) fn watchdog_armed(&self) -> bool {
        !self.facts.interrupted && !self.waiting() && !self.normalizer.tool_running()
    }

    pub(crate) async fn on_answer(&mut self, answer: Option<QuestionAnswer>) {
        self.answer(answer).await;
        self.release_steers().await;
    }

    pub(super) async fn answer(&mut self, answer: Option<QuestionAnswer>) {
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

        let session = form.session.clone();
        let api = self.api.clone();

        self.unsettled
            .insert(answer.native_id.clone(), (session, "form"));
        self.replies.tasks.spawn(async move {
            let landed = submit(&api, &answer, &form).await;

            Replied {
                id: answer.native_id,
                kind: Kind::Form(form),
                landed,
            }
        });
    }
}

async fn submit(api: &SessionApi, answer: &QuestionAnswer, form: &PendingForm) -> bool {
    let id = &answer.native_id;

    if answer.skipped {
        return cancel(api, &form.session, id, SKIPPED).await;
    }

    let replied = match reply_body(&form.fields, &answer.answers) {
        Ok(body) => api.reply_form(&form.session, id, &body).await,
        Err(error) => Err(error),
    };

    /* a stuck form blocks the agent */
    let Err(error) = replied else {
        return true;
    };

    tracing::warn!(%error, "could not answer an opencode form; cancelling it");

    cancel(api, &form.session, id, NO_QUESTIONS).await
}
