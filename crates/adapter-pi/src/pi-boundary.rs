use std::path::Path;

use markhor_contract::reconcile::BoundaryAsk;

use crate::session_file::{PiDirs, find_session};

/* account sessions stay under their agent folder */
pub fn account_dirs(dirs: &PiDirs, config_dir: Option<&Path>) -> PiDirs {
    PiDirs {
        agent: config_dir
            .map(Path::to_path_buf)
            .or_else(|| dirs.agent.clone()),
        ..dirs.clone()
    }
}

/* session file length now; 0 when pi has not written it yet */
pub fn session_boundary(dirs: &PiDirs, ask: &BoundaryAsk) -> Option<u64> {
    let dirs = account_dirs(dirs, ask.config_dir.as_deref());
    let dir = dirs.session_dir(Path::new(&ask.cwd)).ok()?;

    match find_session(&dir, &ask.native_session_id.0) {
        Ok(None) => Some(0),
        Ok(Some(path)) => match std::fs::metadata(&path) {
            Ok(meta) => Some(meta.len()),
            Err(error) => {
                tracing::warn!(path = %path.display(), %error, "pi history length not read");

                None
            }
        },
        Err(error) => {
            tracing::warn!(dir = %dir.display(), %error, "pi history folder not read");

            None
        }
    }
}
