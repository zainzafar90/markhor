use markhor_contract::ids::ProjectId;
use markhor_contract::worktree_settings::{ProjectNewChats, SetProjectNewChats};
use markhor_contract::write::{ConversationMode, CreateConversation};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::worktree::config::{get, put};

const MAX_BASE_BYTES: usize = 255;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewChatDefaults {
    pub start_in: ConversationMode,
    pub base: Option<String>,
}

fn key(project: ProjectId) -> String {
    format!("new_chats:{project}")
}

pub fn new_chats_of(conn: &Connection, project: ProjectId) -> Result<NewChatDefaults, OpError> {
    let Some(text) = get(conn, &key(project))? else {
        return Ok(NewChatDefaults {
            start_in: ConversationMode::InFolder,
            base: None,
        });
    };

    serde_json::from_str(&text)
        .map_err(|error| OpError::Persistence(format!("new chat defaults: {error}")))
}

fn store_new_chats(
    conn: &Connection,
    project: ProjectId,
    defaults: &NewChatDefaults,
) -> Result<(), OpError> {
    let text = serde_json::to_string(defaults)
        .map_err(|error| OpError::Persistence(format!("new chat defaults: {error}")))?;

    put(conn, &key(project), Some(&text))
}

/* same shape resolve_base accepts; empty means head */
fn clean_base(base: Option<String>) -> Result<Option<String>, OpError> {
    let Some(base) = base.map(|text| text.trim().to_owned()) else {
        return Ok(None);
    };

    if base.is_empty() {
        return Ok(None);
    }

    if base.len() > MAX_BASE_BYTES || base.starts_with('-') || base.contains(['\0', ' ']) {
        return Err(OpError::invalid("that base is not a branch or commit"));
    }

    Ok(Some(base))
}

/* an explicit mode or base wins over the project's */
pub fn with_defaults(body: CreateConversation, defaults: NewChatDefaults) -> CreateConversation {
    if body.mode.is_some() || body.base.is_some() || body.reuse_worktree.is_some() {
        return body;
    }

    let worktree = defaults.start_in == ConversationMode::Worktree;

    CreateConversation {
        mode: Some(defaults.start_in),
        base: defaults.base.filter(|_| worktree),
        ..body
    }
}

pub async fn read_new_chats(store: &Store, project: ProjectId) -> Result<ProjectNewChats, OpError> {
    let meta = store.meta();
    let defaults = store.read(move |conn| new_chats_of(conn, project)).await?;

    Ok(ProjectNewChats {
        environment_id: meta.environment_id,
        project_id: project,
        start_in: defaults.start_in,
        base: defaults.base,
    })
}

pub async fn change_new_chats(
    store: &Store,
    project: ProjectId,
    body: SetProjectNewChats,
) -> Result<ProjectNewChats, OpError> {
    let meta = store.meta();
    let defaults = NewChatDefaults {
        start_in: body.start_in,
        base: clean_base(body.base)?,
    };

    store
        .write(move |tx| {
            store_new_chats(tx, project, &defaults)?;

            Ok(ProjectNewChats {
                environment_id: meta.environment_id,
                project_id: project,
                start_in: defaults.start_in,
                base: defaults.base,
            })
        })
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_base_that_could_be_a_flag_is_refused() {
        assert!(clean_base(Some("--force".into())).is_err());
        assert!(clean_base(Some("a b".into())).is_err());
        assert!(clean_base(Some("x".repeat(256))).is_err());
    }

    #[test]
    fn an_empty_base_means_head() {
        assert_eq!(clean_base(Some("  ".into())).unwrap(), None);
        assert_eq!(clean_base(None).unwrap(), None);
        assert_eq!(
            clean_base(Some(" main ".into())).unwrap().as_deref(),
            Some("main")
        );
    }
}
