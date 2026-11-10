use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_newchat::NewChatChoices;
use crate::newchat::newchat_create::NewChat;

#[uniffi::export]
impl MarkhorClient {
    /* the first message sends into this chat */
    pub async fn new_chat_for_files(
        &self,
        project_id: Option<String>,
        agent: AgentKind,
        acp_agent: Option<String>,
        choices: NewChatChoices,
    ) -> Result<String, CoreError> {
        let session = self.session.clone();
        let input =
            NewChat::for_files(project_id, agent, acp_agent.as_deref())?.with_choices(choices)?;

        self.run(async move { session.new_chat_for_files(input).await })
            .await
    }

    /* archives an unused staged chat */
    pub async fn drop_staged_chat(
        &self,
        staged: String,
        used: Option<String>,
        ticket: Option<String>,
    ) -> Result<(), CoreError> {
        let session = self.session.clone();

        self.run(async move {
            session
                .drop_staged_chat(&staged, used.as_deref(), ticket.as_deref())
                .await
        })
        .await
    }
}
