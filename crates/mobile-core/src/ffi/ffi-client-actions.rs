/* Derived from Zeron (MIT, © 2026 Wing) */
use zenro_contract::conversation_marks::MarkChange;

use crate::ffi::ffi_client::ZenroClient;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_ask::{AnswerInput, ApprovalDetail, QuestionDetail};

#[uniffi::export]
impl ZenroClient {
    pub async fn approval_detail(
        &self,
        conversation_id: String,
    ) -> Result<ApprovalDetail, CoreError> {
        let session = self.session.clone();

        self.run(async move { session.approval_detail(&conversation_id).await })
            .await
    }

    pub async fn decide_approval(&self, approval_id: String, allow: bool) -> Result<(), CoreError> {
        let session = self.session.clone();

        self.run(async move { session.decide_approval(&approval_id, allow).await })
            .await
    }

    pub async fn question_detail(
        &self,
        conversation_id: String,
    ) -> Result<QuestionDetail, CoreError> {
        let session = self.session.clone();

        self.run(async move { session.question_detail(&conversation_id).await })
            .await
    }

    pub async fn answer_question(
        &self,
        question_id: String,
        answers: Vec<AnswerInput>,
    ) -> Result<(), CoreError> {
        let session = self.session.clone();

        self.run(async move { session.answer_question(&question_id, answers).await })
            .await
    }

    pub async fn skip_question(&self, question_id: String) -> Result<(), CoreError> {
        let session = self.session.clone();

        self.run(async move { session.skip_question(&question_id).await })
            .await
    }

    pub async fn stop_run(&self, conversation_id: String) -> Result<(), CoreError> {
        let session = self.session.clone();

        self.run(async move { session.stop_run(&conversation_id).await })
            .await
    }

    pub async fn mark_seen(&self, conversation_id: String) -> Result<(), CoreError> {
        let session = self.session.clone();

        self.run(async move { session.mark_seen(&conversation_id).await })
            .await
    }

    /* hides the chat until it has new output */
    pub async fn shelve(&self, conversation_id: String) -> Result<(), CoreError> {
        let session = self.session.clone();

        self.run(async move {
            session
                .mark(&conversation_id, MarkChange::Snooze { until: None })
                .await
        })
        .await
    }

    pub async fn unshelve(&self, conversation_id: String) -> Result<(), CoreError> {
        let session = self.session.clone();

        self.run(async move { session.mark(&conversation_id, MarkChange::Wake {}).await })
            .await
    }
}
