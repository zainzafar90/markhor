use std::path::PathBuf;

use clap::Args;

use crate::store::restore::sync_dir;

#[derive(Debug, Args)]
pub struct SyncPathArgs {
    #[arg(required = true, num_args = 1..)]
    pub paths: Vec<PathBuf>,
}

/* sync_all is F_FULLFSYNC on macOS */
pub fn run_sync_path(args: SyncPathArgs) -> Result<String, String> {
    args.paths.iter().try_for_each(|path| sync_dir(path))?;

    Ok(format!("synced {} paths", args.paths.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn syncs_a_file_and_a_folder_and_rejects_a_missing_path() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("markhor.new");

        std::fs::write(&file, b"x").unwrap();

        let both = SyncPathArgs {
            paths: vec![file, dir.path().to_path_buf()],
        };

        assert_eq!(run_sync_path(both).unwrap(), "synced 2 paths");

        let missing = SyncPathArgs {
            paths: vec![dir.path().join("absent")],
        };

        assert!(run_sync_path(missing).unwrap_err().contains("cannot sync"));
    }
}
