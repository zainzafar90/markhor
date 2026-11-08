use std::str::FromStr;
use std::sync::Arc;

use markhor_contract::ids::ProjectId;
use markhor_contract::reply::ErrorCode;
use markhor_contract::worktree_base::{BaseKind, BaseList};
use markhor_contract::worktree_settings::ProjectNewChats;
use markhor_contract::write::ConversationMode;
use uuid::Uuid;

use crate::cache::cache_models;
use crate::chat::chat_live_settings::view;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_newchat::{BranchList, BranchOption};
use crate::ffi::ffi_records_settings::ModelsView;
use crate::newchat::newchat_options::harness_of;
use crate::session::session_core::Session;
use crate::wire::wire_api_chat as chat_api;
use crate::wire::wire_api_reads as api;
use crate::wire::wire_result::Failure;

const MAX_NAME_BYTES: usize = 255;

/* the server applies this rule too */
fn model_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || "._:/@[]-".contains(c)
}

/* none: the agent's own default */
pub fn clean_model(model: Option<String>) -> Result<Option<String>, CoreError> {
    let Some(model) = model.map(|text| text.trim().to_owned()) else {
        return Ok(None);
    };

    if model.is_empty() || model == "default" {
        return Ok(None);
    }

    if model.len() > MAX_NAME_BYTES || model.starts_with('-') || !model.chars().all(model_char) {
        return Err(CoreError::invalid("that model name is not valid"));
    }

    Ok(Some(model))
}

/* same shape the server accepts as a base */
pub fn clean_base(base: Option<String>) -> Result<Option<String>, CoreError> {
    let Some(base) = base.map(|text| text.trim().to_owned()) else {
        return Ok(None);
    };

    if base.is_empty() {
        return Ok(None);
    }

    if base.len() > MAX_NAME_BYTES || base.starts_with('-') || base.contains(['\0', ' ']) {
        return Err(CoreError::invalid("that branch name is not valid"));
    }

    Ok(Some(base))
}

/* server applies these when nothing is picked */
fn start_branch(list: &BaseList, defaults: Option<&ProjectNewChats>) -> Option<String> {
    defaults
        .filter(|found| found.start_in == ConversationMode::Worktree)
        .and_then(|found| found.base.clone())
        .or_else(|| list.current.clone())
}

pub fn branch_list(list: &BaseList, defaults: Option<&ProjectNewChats>) -> BranchList {
    BranchList {
        current: list.current.clone(),
        starts_from: start_branch(list, defaults),
        branches: list
            .bases
            .iter()
            .map(|base| BranchOption {
                name: base.name.clone(),
                is_remote: base.kind == BaseKind::Remote,
                is_current: base.current,
                is_default: base.is_default,
            })
            .collect(),
    }
}

/* no repo or old server: no menu */
fn offers_no_list(failure: &Failure) -> bool {
    matches!(
        failure.code(),
        Some(ErrorCode::NotAGitRepo | ErrorCode::NotFound)
    )
}

fn project_of(id: Option<String>) -> Result<Option<ProjectId>, CoreError> {
    id.map(|text| Uuid::from_str(&text).map(ProjectId))
        .transpose()
        .map_err(|_| CoreError::invalid("the project is not a valid id"))
}

impl Session {
    #[cfg(test)]
    pub async fn new_chat_models(
        self: &Arc<Self>,
        agent: AgentKind,
    ) -> Result<ModelsView, CoreError> {
        self.new_chat_models_in(agent, None).await
    }

    /* project lists are never saved as this server's list */
    pub async fn new_chat_models_in(
        self: &Arc<Self>,
        agent: AgentKind,
        project_id: Option<String>,
    ) -> Result<ModelsView, CoreError> {
        let project = project_of(project_id)?.filter(|_| agent == AgentKind::Opencode);
        let scoped = project.is_some();
        let transport = self.transport()?;
        let harness = harness_of(agent)?;
        let reply = self.guard(
            &transport,
            chat_api::models(&transport, harness, project).await,
        )?;
        let shown = view(agent, &reply);

        if shown.models.is_empty() {
            return Ok(self.saved_new_chat_models(agent).unwrap_or(shown));
        }

        if !self.demo
            && !scoped
            && let Err(error) = cache_models::save(&self.options.cache_dir, harness, &reply)
        {
            tracing::warn!(class = error.class(), "could not save the model list");
        }

        Ok(shown)
    }

    /* shown at once; the fetch then replaces it */
    pub fn saved_new_chat_models(&self, agent: AgentKind) -> Option<ModelsView> {
        let saved = cache_models::read(&self.options.cache_dir)?;

        Some(view(agent, &saved)).filter(|shown| !shown.models.is_empty())
    }

    /* none when the project has no git repo */
    pub async fn new_chat_branches(
        self: &Arc<Self>,
        project_id: String,
    ) -> Result<Option<BranchList>, CoreError> {
        let id = Uuid::from_str(&project_id)
            .map(ProjectId)
            .map_err(|_| CoreError::invalid("the project is not a valid id"))?;
        let transport = self.transport()?;
        let result = api::project_bases(&transport, id).await;

        if result.as_ref().err().is_some_and(offers_no_list) && self.is_current(&transport) {
            return Ok(None);
        }

        let list = self.guard(&transport, result)?;
        let defaults = api::project_new_chats(&transport, id).await;
        let older_server = defaults.as_ref().err().is_some_and(offers_no_list);
        let defaults = match older_server && self.is_current(&transport) {
            true => None,
            false => Some(self.guard(&transport, defaults)?),
        };

        Ok(Some(branch_list(&list, defaults.as_ref())))
    }
}
