use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_newchat::{AgentOption, ProjectOption, ResumedNewChat};
use crate::newchat::newchat_create::NewChat;

#[uniffi::export]
impl MarkhorClient {
    /* newest activity first */
    pub async fn projects(&self) -> Result<Vec<ProjectOption>, CoreError> {
        let session = self.session.clone();

        self.run(async move { session.project_options().await })
            .await
    }

    /* what the server offers; empty until the first sync */
    pub fn agents(&self) -> Vec<AgentOption> {
        self.session.agent_options()
    }

    /* the chat is made and its first message saved to send; the new id */
    pub async fn create_chat(
        &self,
        project_id: Option<String>,
        agent: AgentKind,
        text: String,
        attachment_ids: Vec<String>,
    ) -> Result<String, CoreError> {
        let session = self.session.clone();
        let input = NewChat::parse(project_id, agent, text, attachment_ids)?;

        self.run(async move { session.create_chat(input).await })
            .await
    }

    /* set when a saved first message is still being created, e.g. after a restart */
    pub fn resumed_new_chat(&self) -> Option<ResumedNewChat> {
        self.session.resumed_new_chat()
    }

    /* waits for that create; the chat id, or an error if it was held or dropped */
    pub async fn await_new_chat(&self, chat_id: String) -> Result<String, CoreError> {
        let session = self.session.clone();

        self.run(async move { session.await_new_chat(&chat_id).await })
            .await
    }
}
