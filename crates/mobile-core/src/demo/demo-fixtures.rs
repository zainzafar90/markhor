use serde::de::DeserializeOwned;

use crate::ffi::ffi_error::CoreError;

pub const CHATS: &str = include_str!("../../../contract/fixtures/conversation-list-outcome.json");
pub const PAGE_DONE: &str = include_str!("../../../contract/fixtures/block-page.json");
pub const PAGE_ACTIVE: &str = include_str!("../../../contract/fixtures/block-page-active-run.json");
pub const APPROVAL: &str = include_str!("../../../contract/fixtures/block-approval.json");
pub const QUESTION: &str = include_str!("../../../contract/fixtures/block-question.json");
pub const TODOS: &str = include_str!("../../../contract/fixtures/reply-todos.json");
pub const TURNS: &str = include_str!("../../../contract/fixtures/reply-turn-list.json");
pub const LIMITS: &str = include_str!("../../../contract/fixtures/reply-usage-limits.json");
pub const PROJECTS: &str = include_str!("../../../contract/fixtures/project-list.json");
pub const ENVIRONMENT: &str = include_str!("../../../contract/fixtures/environment.json");
pub const ACCEPTED: &str = include_str!("../../../contract/fixtures/reply-accepted.json");

pub fn load<T: DeserializeOwned>(name: &str, text: &str) -> Result<T, CoreError> {
    serde_json::from_str(text)
        .map_err(|error| CoreError::internal(format!("demo fixture {name}: {error}")))
}
