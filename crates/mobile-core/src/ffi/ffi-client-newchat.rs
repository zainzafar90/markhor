use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_newchat::{
    AcpAgentOption, AgentOption, BranchList, FolderPage, NewChatChoices, ProjectOption,
    ResumedNewChat,
};
use crate::ffi::ffi_records_settings::ModelsView;
use crate::newchat::newchat_create::NewChat;

#[uniffi::export]
impl MarkhorClient {
    /* newest activity first */
    pub async fn projects(&self) -> Result<Vec<ProjectOption>, CoreError> {
        let session = self.session.clone();

        self.run(async move { session.project_options().await })
            .await
    }

    /* path is relative to home; empty is home */
    pub async fn browse_folders(
        &self,
        path: String,
        cursor: Option<String>,
    ) -> Result<FolderPage, CoreError> {
        let session = self.session.clone();

        self.run(async move { session.browse_folders(path, cursor).await })
            .await
    }

    pub async fn open_folder(&self, absolute_path: String) -> Result<ProjectOption, CoreError> {
        let session = self.session.clone();

        self.run(async move { session.open_folder(absolute_path).await })
            .await
    }

    /* empty until the first sync */
    pub fn agents(&self) -> Vec<AgentOption> {
        self.session.agent_options()
    }

    /* empty until the first sync */
    pub fn acp_agents(&self) -> Vec<AcpAgentOption> {
        self.session.acp_agent_options()
    }

    /* model rides the first message */
    pub async fn create_acp_chat_with(
        &self,
        project_id: Option<String>,
        acp_agent: String,
        text: String,
        attachment_ids: Vec<String>,
        choices: NewChatChoices,
    ) -> Result<String, CoreError> {
        let session = self.session.clone();
        let input = NewChat::parse_acp(project_id, &acp_agent, text, attachment_ids)?
            .with_choices(choices)?;

        self.run(async move { session.create_chat(input).await })
            .await
    }

    /* that agent's own models; empty when unknown */
    pub async fn new_chat_acp_models(&self, acp_agent: String) -> Result<ModelsView, CoreError> {
        let session = self.session.clone();

        self.run(async move { session.new_chat_acp_models(acp_agent).await })
            .await
    }

    /* model on the message, branch on create */
    pub async fn create_chat_with(
        &self,
        project_id: Option<String>,
        agent: AgentKind,
        text: String,
        attachment_ids: Vec<String>,
        choices: NewChatChoices,
    ) -> Result<String, CoreError> {
        let session = self.session.clone();
        let input =
            NewChat::parse(project_id, agent, text, attachment_ids)?.with_choices(choices)?;

        self.run(async move { session.create_chat(input).await })
            .await
    }

    /* once: why the branch may be old */
    pub fn take_base_note(&self, chat_id: String) -> Option<String> {
        self.session.take_base_note(&chat_id)
    }

    /* this server's last list; none yet */
    pub fn saved_new_chat_models(&self, agent: AgentKind) -> Option<ModelsView> {
        self.session.saved_new_chat_models(agent)
    }

    /* this server's models; the project scopes OpenCode */
    pub async fn new_chat_models(
        &self,
        agent: AgentKind,
        project_id: Option<String>,
    ) -> Result<ModelsView, CoreError> {
        let session = self.session.clone();

        self.run(async move { session.new_chat_models_in(agent, project_id).await })
            .await
    }

    /* none: no repo, or the server cannot list */
    pub async fn new_chat_branches(
        &self,
        project_id: String,
    ) -> Result<Option<BranchList>, CoreError> {
        let session = self.session.clone();

        self.run(async move { session.new_chat_branches(project_id).await })
            .await
    }

    /* set while a saved first message is created */
    pub fn resumed_new_chat(&self) -> Option<ResumedNewChat> {
        self.session.resumed_new_chat()
    }

    /* errors if the create was held or dropped */
    pub async fn await_new_chat(&self, chat_id: String) -> Result<String, CoreError> {
        let session = self.session.clone();

        self.run(async move { session.await_new_chat(&chat_id).await })
            .await
    }
}
