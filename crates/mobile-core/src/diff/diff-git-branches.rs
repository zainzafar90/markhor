use std::sync::Arc;

use markhor_contract::git_action::{GitActionReply, GitBranchBody};
use markhor_contract::git_status::GitBranchList;
use markhor_contract::ids::ConversationId;

use crate::diff::diff_branch_name::{NAME_CAP, branch_name};
use crate::diff::diff_git_outcome::{GitOutcome, outcome};
use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::session::session_core::Session;
use crate::session::session_ids::conversation_id;
use crate::wire::wire_request::Request;
use crate::wire::wire_result::ApiResult;
use crate::wire::wire_routes::{chat_path, query_string};
use crate::wire::wire_transport::{Transport, call, post_json};

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BranchChoices {
    pub current: Option<String>,
    pub branches: Vec<String>,
    pub truncated: bool,
}

impl From<GitBranchList> for BranchChoices {
    fn from(list: GitBranchList) -> Self {
        Self {
            current: list.current,
            branches: list.branches,
            truncated: list.truncated,
        }
    }
}

/* blank means no filter; long text is cut to the name cap */
fn search_query(text: Option<&str>) -> String {
    let found: String = text
        .unwrap_or_default()
        .trim()
        .chars()
        .take(NAME_CAP)
        .collect();
    let found = found.trim_end().to_owned();

    query_string(&[("q", Some(found).filter(|text| !text.is_empty()))])
}

async fn list(
    transport: &Transport,
    id: ConversationId,
    search: Option<&str>,
) -> ApiResult<GitBranchList> {
    let query = search_query(search);

    call(
        transport,
        Request::get(chat_path(id, &format!("git/branches{query}"))),
    )
    .await
}

async fn change(
    transport: &Transport,
    id: ConversationId,
    tail: &str,
    name: String,
) -> ApiResult<GitActionReply> {
    post_json(transport, chat_path(id, tail), &GitBranchBody { name }).await
}

impl Session {
    async fn git_branches(
        self: &Arc<Self>,
        chat: &str,
        search: Option<&str>,
        ticket: Option<&str>,
    ) -> Result<BranchChoices, CoreError> {
        let id = conversation_id(chat)?;
        let transport = self.pinned_with_ticket(ticket)?;
        let result = list(&transport, id, search).await.map(BranchChoices::from);

        self.guard(&transport, result)
    }

    async fn git_change_branch(
        self: &Arc<Self>,
        chat: &str,
        tail: &str,
        name: String,
        ticket: Option<&str>,
    ) -> Result<GitOutcome, CoreError> {
        let id = conversation_id(chat)?;
        let transport = self.pinned_with_ticket(ticket)?;
        let result = outcome(change(&transport, id, tail, name).await);

        self.guard(&transport, result)
    }
}

#[uniffi::export]
impl MarkhorClient {
    /* local branches, newest first; search narrows the list */
    pub async fn chat_branches(
        &self,
        conversation_id: String,
        search: Option<String>,
        ticket: Option<String>,
    ) -> Result<BranchChoices, CoreError> {
        let session = self.session.clone();

        self.run(async move {
            session
                .git_branches(&conversation_id, search.as_deref(), ticket.as_deref())
                .await
        })
        .await
    }

    /* Nothing means already on that branch */
    pub async fn chat_switch_branch(
        &self,
        conversation_id: String,
        name: String,
        ticket: Option<String>,
    ) -> Result<GitOutcome, CoreError> {
        let session = self.session.clone();
        let name = branch_name(&name)?;

        self.run(async move {
            session
                .git_change_branch(&conversation_id, "git/switch", name, ticket.as_deref())
                .await
        })
        .await
    }

    pub async fn chat_create_branch(
        &self,
        conversation_id: String,
        name: String,
        ticket: Option<String>,
    ) -> Result<GitOutcome, CoreError> {
        let session = self.session.clone();
        let name = branch_name(&name)?;

        self.run(async move {
            session
                .git_change_branch(&conversation_id, "git/branch", name, ticket.as_deref())
                .await
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_search_sends_no_query() {
        assert_eq!(search_query(None), "");
        assert_eq!(search_query(Some("  \n ")), "");
    }

    #[test]
    fn search_is_trimmed_and_encoded() {
        assert_eq!(search_query(Some(" feat/a b&c ")), "?q=feat%2Fa+b%26c");
    }

    #[test]
    fn search_is_capped() {
        let long = "x".repeat(NAME_CAP + 50);

        assert_eq!(
            search_query(Some(&long)),
            format!("?q={}", "x".repeat(NAME_CAP))
        );
    }
}
