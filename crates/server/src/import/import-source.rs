use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use markhor_contract::adapter::Adapter;
use markhor_contract::harness::Harness;
use markhor_contract::reply::ErrorCode;
use markhor_contract::session_store::{SessionError, SessionStore};

use crate::adapter_select::Adapters;
use crate::op_error::OpError;

/* local disk; a stuck mount must not hang the request */
const READ_TIMEOUT: Duration = Duration::from_secs(10);

/* the real folder first, then the project's own path */
pub fn project_folders(path: &str) -> Vec<PathBuf> {
    let stored = PathBuf::from(path);
    let mut folders: Vec<PathBuf> = std::fs::canonicalize(&stored).into_iter().collect();

    if !folders.contains(&stored) {
        folders.push(stored);
    }

    folders
}

pub fn session_adapter(adapters: &Adapters, harness: Harness) -> Result<Arc<dyn Adapter>, OpError> {
    let adapter = adapters.get(harness).cloned().ok_or_else(|| {
        OpError::rejected(
            ErrorCode::Unsupported,
            format!("harness {} is not enabled on this server", harness.as_str()),
        )
    })?;

    if adapter.sessions().is_none() {
        return Err(session_error(SessionError::Unsupported));
    }

    Ok(adapter)
}

/* file reads run off the async threads */
pub async fn with_sessions<T, F>(adapter: Arc<dyn Adapter>, read: F) -> Result<T, OpError>
where
    T: Send + 'static,
    F: FnOnce(&dyn SessionStore) -> Result<T, SessionError> + Send + 'static,
{
    let task = tokio::task::spawn_blocking(move || match adapter.sessions() {
        Some(store) => read(store),
        None => Err(SessionError::Unsupported),
    });

    match tokio::time::timeout(READ_TIMEOUT, task).await {
        Ok(Ok(result)) => result.map_err(session_error),
        Ok(Err(error)) => Err(OpError::Persistence(format!(
            "session read stopped: {error}"
        ))),
        Err(_) => Err(OpError::Persistence(
            "reading the agent's session files took too long".to_owned(),
        )),
    }
}

pub fn session_error(error: SessionError) -> OpError {
    let code = match error {
        SessionError::NotFound => ErrorCode::NotFound,
        SessionError::Unsupported | SessionError::NoHome => ErrorCode::Unsupported,
        SessionError::InvalidId | SessionError::OtherFolder(_) | SessionError::Empty => {
            ErrorCode::Invalid
        }
        SessionError::Unreadable(_) => ErrorCode::PathNotFound,
    };

    OpError::rejected(code, error.to_string())
}

/* the machine whose files are listed */
pub fn host_name() -> String {
    let mut buffer = [0u8; 256];
    /* SAFETY: the buffer outlives the call */
    let status = unsafe { libc::gethostname(buffer.as_mut_ptr().cast(), buffer.len()) };

    if status != 0 {
        return "this server".to_owned();
    }

    let end = buffer
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(buffer.len());

    String::from_utf8_lossy(&buffer[..end]).into_owned()
}
