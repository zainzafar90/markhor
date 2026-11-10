use std::io::Read;
use std::path::Path;

use markhor_contract::ids::{EnvironmentId, ProjectId};
use markhor_contract::project_file::{PROJECT_FILE_NAME, ProjectFile};

use crate::op_error::OpError;
use crate::project::file_parse::parse_project_file;

const MAX_FILE_BYTES: u64 = 64 * 1024;

enum FileRead {
    Missing,
    Text(String),
    Refused(String),
}

/* a symlink could point outside the project */
fn read_text(root: &Path) -> Result<FileRead, OpError> {
    let path = root.join(PROJECT_FILE_NAME);
    let meta = match std::fs::symlink_metadata(&path) {
        Ok(meta) => meta,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(FileRead::Missing),
        Err(error) => {
            return Err(OpError::Persistence(format!(
                "{PROJECT_FILE_NAME}: {error}"
            )));
        }
    };

    if !meta.is_file() {
        return Ok(FileRead::Refused(format!(
            "{PROJECT_FILE_NAME} must be a plain file"
        )));
    }

    if meta.len() > MAX_FILE_BYTES {
        return Ok(FileRead::Refused(format!(
            "{PROJECT_FILE_NAME} is over {MAX_FILE_BYTES} bytes"
        )));
    }

    let mut text = String::new();

    std::fs::File::open(&path)
        .and_then(|file| file.take(MAX_FILE_BYTES).read_to_string(&mut text))
        .map_err(|error| OpError::Persistence(format!("{PROJECT_FILE_NAME}: {error}")))?;

    Ok(FileRead::Text(text))
}

/* nothing here runs or is stored */
pub fn load_project_file(
    environment_id: EnvironmentId,
    project_id: ProjectId,
    root: &Path,
) -> Result<ProjectFile, OpError> {
    let mut reply = ProjectFile {
        environment_id,
        project_id,
        found: false,
        scripts: Vec::new(),
        ignored: Vec::new(),
        problem: None,
    };

    let text = match read_text(root)? {
        FileRead::Missing => return Ok(reply),
        FileRead::Refused(problem) => {
            reply.found = true;
            reply.problem = Some(problem);

            return Ok(reply);
        }
        FileRead::Text(text) => text,
    };

    reply.found = true;

    match parse_project_file(&text) {
        Ok(parsed) => {
            if !parsed.ignored.is_empty() {
                tracing::info!(%project_id, ignored = ?parsed.ignored, "project file fields ignored");
            }

            reply.scripts = parsed.scripts;
            reply.ignored = parsed.ignored;
        }
        Err(problem) => {
            tracing::warn!(%project_id, %problem, "project file refused");
            reply.problem = Some(problem);
        }
    }

    Ok(reply)
}

#[cfg(test)]
mod tests {
    use super::load_project_file;
    use markhor_contract::ids::{EnvironmentId, ProjectId};

    fn load(dir: &std::path::Path) -> markhor_contract::project_file::ProjectFile {
        load_project_file(EnvironmentId::new_v7(), ProjectId::new_v7(), dir).unwrap()
    }

    #[test]
    fn a_folder_without_the_file_is_not_found() {
        let dir = tempfile::tempdir().unwrap();

        assert!(!load(dir.path()).found);
    }

    #[test]
    fn a_valid_file_is_read_and_a_bad_one_is_a_problem() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("markhor.json");

        std::fs::write(
            &file,
            r#"{"scripts":[{"name":"dev","command":"npm run dev"}]}"#,
        )
        .unwrap();
        assert_eq!(load(dir.path()).scripts.len(), 1);

        std::fs::write(&file, "{").unwrap();

        let bad = load(dir.path());

        assert!(bad.found && bad.scripts.is_empty() && bad.problem.is_some());
    }

    #[test]
    fn a_symlinked_file_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("real.json");

        std::fs::write(&target, "{}").unwrap();
        std::os::unix::fs::symlink(&target, dir.path().join("markhor.json")).unwrap();

        assert!(load(dir.path()).problem.is_some());
    }
}
