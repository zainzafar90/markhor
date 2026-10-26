use std::io::Read;
use std::path::{Component, Path, PathBuf};

use zenro_contract::reply::ErrorCode;

use crate::op_error::OpError;

pub const MAX_READ_BYTES: u64 = 1024 * 1024;
const MAX_PATH_BYTES: usize = 4096;
const MAX_PATH_PARTS: usize = 256;

#[derive(Debug, PartialEq, Eq)]
pub struct ReadFile {
    pub size: u64,
    pub text: String,
    pub truncated: bool,
}

/* plain relative parts only; hidden files allowed */
pub fn relative_file(text: &str) -> Result<PathBuf, OpError> {
    let bad = || OpError::invalid("path must be a relative file path inside the chat folder");

    if text.is_empty() || text.len() > MAX_PATH_BYTES || text.contains('\0') {
        return Err(bad());
    }

    let mut relative = PathBuf::new();

    for component in Path::new(text).components() {
        match component {
            Component::Normal(part) => relative.push(part),
            Component::CurDir => {}
            _ => return Err(bad()),
        }
    }

    if relative.as_os_str().is_empty() || relative.components().count() > MAX_PATH_PARTS {
        return Err(bad());
    }

    Ok(relative)
}

/* symlinks may not leave the folder */
pub fn resolve_regular_file(
    root: &Path,
    relative: &Path,
) -> Result<(PathBuf, std::fs::Metadata), OpError> {
    let missing = || OpError::rejected(ErrorCode::PathNotFound, "no file at that path");
    let root = std::fs::canonicalize(root).map_err(|_| missing())?;
    let target = std::fs::canonicalize(root.join(relative)).map_err(|_| missing())?;

    if !target.starts_with(&root) {
        return Err(OpError::rejected(
            ErrorCode::PathOutsideHome,
            "the file resolves outside the chat folder",
        ));
    }

    let metadata = std::fs::metadata(&target).map_err(|_| missing())?;

    if !metadata.is_file() {
        return Err(OpError::invalid("that path is not a regular file"));
    }

    Ok((target, metadata))
}

pub fn read_file(root: &Path, relative: &Path) -> Result<ReadFile, OpError> {
    let missing = || OpError::rejected(ErrorCode::PathNotFound, "no file at that path");
    let (target, metadata) = resolve_regular_file(root, relative)?;
    let file = std::fs::File::open(&target).map_err(|_| missing())?;
    let mut bytes = Vec::new();

    file.take(MAX_READ_BYTES)
        .read_to_end(&mut bytes)
        .map_err(|error| OpError::Persistence(format!("cannot read the file: {error}")))?;

    if bytes.contains(&0) {
        return Err(OpError::rejected(
            ErrorCode::Unsupported,
            "a binary file has no text preview",
        ));
    }

    Ok(ReadFile {
        size: metadata.len(),
        truncated: metadata.len() > bytes.len() as u64,
        text: String::from_utf8_lossy(&bytes).into_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_absolute_and_empty_paths_are_refused() {
        for text in ["", "/etc/passwd", "../x", "a/../../b", "a\0b"] {
            assert!(relative_file(text).is_err(), "{text:?}");
        }

        assert_eq!(
            relative_file("./src/.env").unwrap(),
            PathBuf::from("src/.env")
        );
    }

    #[test]
    fn text_is_read_but_binaries_and_symlink_escapes_are_refused() {
        let outside = tempfile::tempdir().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();

        std::fs::write(root.join("a.txt"), "hi\n").unwrap();
        std::fs::write(root.join("b.bin"), [0u8, 1, 2]).unwrap();
        std::fs::write(outside.path().join("secret"), "no").unwrap();
        std::os::unix::fs::symlink(outside.path().join("secret"), root.join("link")).unwrap();

        let read = read_file(root, Path::new("a.txt")).unwrap();

        assert_eq!(
            (read.text.as_str(), read.size, read.truncated),
            ("hi\n", 3, false)
        );
        assert_eq!(
            read_file(root, Path::new("b.bin")).unwrap_err().code(),
            ErrorCode::Unsupported
        );
        assert_eq!(
            read_file(root, Path::new("link")).unwrap_err().code(),
            ErrorCode::PathOutsideHome
        );
    }

    #[test]
    fn resolving_refuses_directories_and_symlink_escapes_but_returns_the_canonical_file() {
        let outside = tempfile::tempdir().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();

        std::fs::create_dir(root.join("sub")).unwrap();
        std::fs::write(root.join("a.txt"), "hi").unwrap();
        std::fs::write(outside.path().join("secret"), "no").unwrap();
        std::os::unix::fs::symlink(outside.path().join("secret"), root.join("link")).unwrap();

        let (path, metadata) = resolve_regular_file(root, Path::new("a.txt")).unwrap();

        assert_eq!(path, std::fs::canonicalize(root).unwrap().join("a.txt"));
        assert_eq!(metadata.len(), 2);
        assert_eq!(
            resolve_regular_file(root, Path::new("sub"))
                .unwrap_err()
                .code(),
            ErrorCode::Invalid
        );
        assert_eq!(
            resolve_regular_file(root, Path::new("link"))
                .unwrap_err()
                .code(),
            ErrorCode::PathOutsideHome
        );
    }

    #[test]
    fn a_large_file_is_cut_at_the_cap_and_marked_truncated() {
        let dir = tempfile::tempdir().unwrap();
        let size = usize::try_from(MAX_READ_BYTES).unwrap() + 10;

        std::fs::write(dir.path().join("big.txt"), "a".repeat(size)).unwrap();

        let read = read_file(dir.path(), Path::new("big.txt")).unwrap();

        assert_eq!(read.text.len() as u64, MAX_READ_BYTES);
        assert!(read.truncated);
    }
}
