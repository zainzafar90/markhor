use std::ffi::OsStr;
use std::path::PathBuf;

use crate::files::write_fd::Dir;
use crate::op_error::OpError;

pub struct PinnedWorktree {
    pub parent: Dir,
    pub name: String,
}

impl PinnedWorktree {
    pub fn path(&self) -> Result<PathBuf, OpError> {
        self.parent
            .current_path()
            .map(|path| path.join(&self.name))
            .map_err(|error| OpError::invalid(format!("cannot locate pinned worktree: {error}")))
    }

    pub fn folder(&self) -> Result<Dir, OpError> {
        self.parent
            .descend(OsStr::new(&self.name), false)
            .map_err(|error| OpError::invalid(format!("cannot pin created worktree: {error}")))
    }
}
