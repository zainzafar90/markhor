/* Derived from Zeron (MIT, © 2026 Wing) */
use markhor_contract::conversation_marks::MarkChange;

use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_ask::{AnswerInput, ApprovalDetail, QuestionDetail};

#[uniffi::export]
impl MarkhorClient {
    pub async fn approval_detail(
        &self,
        conversation_id: String,
        ticket: Option<String>,
    ) -> Result<ApprovalDetail, CoreError> {
        let session = self.session.clone();

        self.run(async move {
            session
                .approval_detail(&conversation_id, ticket.as_deref())
                .await
        })
        .await
    }

    pub async fn decide_approval(
        &self,
        approval_id: String,
        allow: bool,
        ticket: Option<String>,
    ) -> Result<(), CoreError> {
        let session = self.session.clone();

        self.run(async move {
            session
                .decide_approval(&approval_id, allow, ticket.as_deref())
                .await
        })
        .await
    }

    pub async fn question_detail(
        &self,
        conversation_id: String,
        ticket: Option<String>,
    ) -> Result<QuestionDetail, CoreError> {
        let session = self.session.clone();

        self.run(async move {
            session
                .question_detail(&conversation_id, ticket.as_deref())
                .await
        })
        .await
    }

    pub async fn answer_question(
        &self,
        question_id: String,
        answers: Vec<AnswerInput>,
        ticket: Option<String>,
    ) -> Result<(), CoreError> {
        let session = self.session.clone();

        self.run(async move {
            session
                .answer_question(&question_id, answers, ticket.as_deref())
                .await
        })
        .await
    }

    pub async fn skip_question(
        &self,
        question_id: String,
        ticket: Option<String>,
    ) -> Result<(), CoreError> {
        let session = self.session.clone();

        self.run(async move { session.skip_question(&question_id, ticket.as_deref()).await })
            .await
    }

    pub async fn stop_run(
        &self,
        conversation_id: String,
        ticket: Option<String>,
    ) -> Result<(), CoreError> {
        let session = self.session.clone();

        self.run(async move { session.stop_run(&conversation_id, ticket.as_deref()).await })
            .await
    }

    pub async fn mark_seen(
        &self,
        conversation_id: String,
        ticket: Option<String>,
    ) -> Result<(), CoreError> {
        let session = self.session.clone();

        self.run(async move { session.mark_seen(&conversation_id, ticket.as_deref()).await })
            .await
    }

    pub async fn shelve(
        &self,
        conversation_id: String,
        ticket: Option<String>,
    ) -> Result<(), CoreError> {
        let session = self.session.clone();

        self.run(async move {
            session
                .mark(
                    &conversation_id,
                    MarkChange::Snooze { until: None },
                    ticket.as_deref(),
                )
                .await
        })
        .await
    }

    pub async fn unshelve(
        &self,
        conversation_id: String,
        ticket: Option<String>,
    ) -> Result<(), CoreError> {
        let session = self.session.clone();

        self.run(async move {
            session
                .mark(&conversation_id, MarkChange::Wake {}, ticket.as_deref())
                .await
        })
        .await
    }
}
