use std::path::{Path, PathBuf};

use zenro_contract::project::ReferenceDir;
use zenro_contract::reply::ErrorCode;

use crate::op_error::OpError;

/* the id must equal a listed path byte for byte */
pub fn pick_root(
    chat_cwd: &Path,
    references: &[ReferenceDir],
    root_id: Option<&str>,
) -> Result<PathBuf, OpError> {
    let Some(id) = root_id else {
        return Ok(chat_cwd.to_path_buf());
    };

    let listed = references
        .iter()
        .find(|reference| reference.path == id)
        .ok_or_else(|| {
            OpError::rejected(
                ErrorCode::PathOutsideHome,
                "not a listed reference folder",
            )
        })?;
    let path = PathBuf::from(&listed.path);

    if !path.is_dir() {
        return Err(OpError::rejected(
            ErrorCode::PathNotFound,
            "the reference folder is gone",
        ));
    }

    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference(path: &Path) -> ReferenceDir {
        ReferenceDir {
            path: path.to_string_lossy().into_owned(),
            hint: None,
        }
    }

    #[test]
    fn no_root_id_means_the_chat_folder() {
        let cwd = Path::new("/work/site");

        assert_eq!(pick_root(cwd, &[], None).unwrap(), cwd);
    }

    #[test]
    fn a_listed_reference_is_picked_by_its_exact_path() {
        let dir = tempfile::tempdir().unwrap();
        let refs = [reference(dir.path())];
        let id = dir.path().to_string_lossy().into_owned();

        assert_eq!(
            pick_root(Path::new("/work"), &refs, Some(&id)).unwrap(),
            dir.path()
        );
    }

    #[test]
    fn unlisted_trailing_slash_and_dot_dot_ids_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        let refs = [reference(dir.path())];
        let listed = dir.path().to_string_lossy().into_owned();
        let tried = [
            other.path().to_string_lossy().into_owned(),
            format!("{listed}/"),
            format!("{listed}/../{}", other.path().display()),
            format!("{listed}/.."),
            String::new(),
            "/".to_owned(),
        ];

        for id in tried {
            let error = pick_root(Path::new("/work"), &refs, Some(&id)).unwrap_err();

            assert_eq!(error.code(), ErrorCode::PathOutsideHome, "{id:?}");
        }
    }

    #[test]
    fn a_listed_reference_that_was_deleted_reads_as_gone() {
        let dir = tempfile::tempdir().unwrap();
        let gone = dir.path().join("moved");
        let refs = [reference(&gone)];
        let id = gone.to_string_lossy().into_owned();

        assert_eq!(
            pick_root(dir.path(), &refs, Some(&id)).unwrap_err().code(),
            ErrorCode::PathNotFound
        );

        std::fs::write(&gone, "a file, not a folder").unwrap();

        assert_eq!(
            pick_root(dir.path(), &refs, Some(&id)).unwrap_err().code(),
            ErrorCode::PathNotFound
        );
    }
}
