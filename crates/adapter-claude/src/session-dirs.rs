use std::io;
use std::path::{Path, PathBuf};

use zenro_contract::session_lines::modified_ms;
use zenro_contract::session_store::{SOURCE_FILE_CAP, is_uuid};

/* Claude cuts long folder names and adds a hash */
const ENCODED_CAP: usize = 200;

#[derive(Debug, Clone)]
pub struct Candidate {
    pub path: PathBuf,
    pub id: String,
    pub modified_ms: u64,
    pub size_bytes: u64,
}

/* Claude's folder name: every non-alphanumeric becomes "-" */
pub fn encode_folder(folder: &Path) -> String {
    folder
        .to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

fn dir_matches(name: &str, encoded: &[String]) -> bool {
    encoded.iter().any(|encoded| {
        name == encoded
            || (encoded.len() > ENCODED_CAP && name.starts_with(&encoded[..ENCODED_CAP]))
    })
}

/* stat only; newest first */
pub fn candidates(root: &Path, folders: &[PathBuf]) -> io::Result<(Vec<Candidate>, bool)> {
    let encoded: Vec<String> = folders.iter().map(|folder| encode_folder(folder)).collect();
    let projects = match std::fs::read_dir(root.join("projects")) {
        Ok(projects) => projects,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok((Vec::new(), false)),
        Err(error) => return Err(error),
    };
    let mut found = Vec::new();

    for project in projects.flatten() {
        if dir_matches(&project.file_name().to_string_lossy(), &encoded) {
            collect_dir(&project.path(), &mut found)?;
        }
    }

    found.sort_by(|a, b| (b.modified_ms, &b.id).cmp(&(a.modified_ms, &a.id)));

    let truncated = found.len() > SOURCE_FILE_CAP;

    found.truncate(SOURCE_FILE_CAP);

    Ok((found, truncated))
}

fn collect_dir(dir: &Path, found: &mut Vec<Candidate>) -> io::Result<()> {
    for entry in std::fs::read_dir(dir)?.flatten() {
        let path = entry.path();
        let Some(id) = session_id(&path) else {
            continue;
        };
        let Ok(metadata) = entry.metadata() else {
            continue;
        };

        if metadata.is_file() {
            found.push(Candidate {
                path,
                id,
                modified_ms: modified_ms(&metadata),
                size_bytes: metadata.len(),
            });
        }
    }

    Ok(())
}

/* sidechain files are not sessions; ids are UUIDs */
fn session_id(path: &Path) -> Option<String> {
    if path.extension()? != "jsonl" {
        return None;
    }

    let stem = path.file_stem()?.to_str()?;

    is_uuid(stem).then(|| stem.to_owned())
}
