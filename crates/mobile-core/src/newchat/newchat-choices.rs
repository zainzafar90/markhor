use std::str::FromStr;
use std::sync::Arc;

use markhor_contract::ids::ProjectId;
use markhor_contract::reply::ErrorCode;
use markhor_contract::worktree_base::{BaseKind, BaseList};
use uuid::Uuid;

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

/* same rule the server applies to a model name */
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

pub fn branch_list(list: &BaseList) -> BranchList {
    BranchList {
        current: list.current.clone(),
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

/* not a repo, or a server too old to list: no menu */
fn offers_no_list(failure: &Failure) -> bool {
    matches!(
        failure.code(),
        Some(ErrorCode::NotAGitRepo | ErrorCode::NotFound)
    )
}

impl Session {
    pub async fn new_chat_models(
        self: &Arc<Self>,
        agent: AgentKind,
    ) -> Result<ModelsView, CoreError> {
        let transport = self.transport()?;
        let harness = harness_of(agent)?;
        let reply = self.guard(&transport, chat_api::models(&transport, harness).await)?;

        Ok(view(agent, &reply))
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

        Ok(Some(branch_list(&list)))
    }
}
