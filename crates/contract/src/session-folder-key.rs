/* ported from T3 Code (MIT): apps/server/src/project/AgentSessionScanner.ts */
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

/* one stat names a folder through any symlink */
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderKey {
    Inode { dev: u64, ino: u64 },
    Path(PathBuf),
}

pub fn folder_key(folder: &Path) -> FolderKey {
    if let Ok(meta) = std::fs::metadata(folder)
        && meta.ino() > 0
    {
        return FolderKey::Inode {
            dev: meta.dev(),
            ino: meta.ino(),
        };
    }

    FolderKey::Path(std::fs::canonicalize(folder).unwrap_or_else(|_| folder.to_path_buf()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_folder_is_keyed_by_its_path() {
        let gone = Path::new("/definitely/not/here");

        assert_eq!(folder_key(gone), FolderKey::Path(gone.to_path_buf()));
    }
}
