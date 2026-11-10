use std::path::{Path, PathBuf};

use crate::files::edits_switch::FileEdits;
use crate::server_start_error::StartError;

/* created if missing, then made canonical */
pub fn prepare_data_dir(dir: &Path) -> Result<PathBuf, StartError> {
    std::fs::create_dir_all(dir)
        .and_then(|()| std::fs::canonicalize(dir))
        .map_err(|error| StartError::DataDir(format!("{}: {error}", dir.display())))
}

pub fn load_file_edits(dir: &Path) -> Result<FileEdits, StartError> {
    FileEdits::load(dir).map_err(|error| StartError::DataDir(format!("file edits switch: {error}")))
}

/* after the lock; set once per process */
pub fn use_data_dir(dir: &Path) {
    markhor_run_cgroup::use_data_dir(dir);
    crate::secrets::approvals::use_data_dir(dir);
}
