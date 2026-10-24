use std::path::{Path, PathBuf};

use zenro_contract::reply::ErrorCode;
use zenro_contract::write::{ConversationMode, CreateConversation};

use crate::op_error::OpError;

pub const DEFAULT_TITLE: &str = "New chat";
const MAX_TITLE_CHARS: usize = 200;

pub fn validate_title(title: Option<&str>) -> Result<String, OpError> {
    let Some(title) = title else {
        return Ok(DEFAULT_TITLE.to_owned());
    };

    checked_title(title, MAX_TITLE_CHARS)
}

pub fn checked_title(title: &str, max_chars: usize) -> Result<String, OpError> {
    let trimmed = title.trim();

    if trimmed.is_empty() || trimmed.chars().count() > max_chars {
        return Err(OpError::invalid(format!(
            "title must be 1 to {max_chars} characters"
        )));
    }

    if trimmed.chars().any(char::is_control) {
        return Err(OpError::invalid(
            "title must not contain control characters",
        ));
    }

    Ok(trimmed.to_owned())
}

pub fn resolve_cwd(requested: Option<&str>, scratch: &Path) -> Result<String, OpError> {
    let Some(requested) = requested else {
        std::fs::create_dir_all(scratch).map_err(|error| {
            OpError::Persistence(format!("cannot create scratch directory: {error}"))
        })?;

        return path_text(scratch.to_path_buf());
    };

    let path = Path::new(requested);

    if !path.is_absolute() {
        return Err(OpError::invalid("cwd must be an absolute path"));
    }

    let canonical = std::fs::canonicalize(path)
        .map_err(|_| OpError::invalid("cwd must be an existing directory"))?;

    if !canonical.is_dir() {
        return Err(OpError::invalid("cwd must be an existing directory"));
    }

    path_text(canonical)
}

fn path_text(path: PathBuf) -> Result<String, OpError> {
    path.into_os_string()
        .into_string()
        .map_err(|_| OpError::invalid("cwd must be valid UTF-8"))
}

/* integrator: project chats land with the server work */
pub fn reject_project_chat(body: &CreateConversation) -> Result<(), OpError> {
    if body.project_id.is_some() || body.mode == Some(ConversationMode::Worktree) {
        return Err(OpError::rejected(
            ErrorCode::Unsupported,
            "project chats are not built yet",
        ));
    }

    Ok(())
}
