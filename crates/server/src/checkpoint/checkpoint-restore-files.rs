use std::io;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Component, Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

use crate::checkpoint::git::GitEnv;
use crate::checkpoint::restore_tree::Entry;
use crate::git::command::{Tool, command, kill_group};

const FILE_MODE: u32 = 0o644;
const EXEC_MODE: u32 = 0o755;
const WRITE_BUDGET: Duration = Duration::from_secs(60);
const SYMLINK_MODE: &str = "120000";
/* a lying header cannot make us allocate more */
const FIRST_ALLOCATION: usize = 1024 * 1024;

/* a saved path under the work tree, never through a link or out of it */
pub fn safe_target(root: &Path, relative: &str) -> io::Result<PathBuf> {
    let mut target = root.to_path_buf();
    let mut parts = Path::new(relative).components().peekable();

    while let Some(part) = parts.next() {
        let Component::Normal(name) = part else {
            return Err(refused(relative, "is not a plain relative path"));
        };

        if name == ".git" {
            return Err(refused(relative, "is inside .git"));
        }

        target.push(name);

        let through_link = parts.peek().is_some()
            && std::fs::symlink_metadata(&target).is_ok_and(|meta| meta.file_type().is_symlink());

        if through_link {
            return Err(refused(relative, "goes through a symlink"));
        }
    }

    Ok(target)
}

fn refused(path: &str, why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, format!("{path} {why}"))
}

/* remove the file, then any folders it leaves empty */
pub fn delete_path(root: &Path, relative: &str) -> io::Result<()> {
    let target = safe_target(root, relative)?;

    match std::fs::remove_file(&target) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    }

    let mut folder = target.parent();

    while let Some(dir) = folder.filter(|dir| *dir != root) {
        if std::fs::remove_dir(dir).is_err() {
            break;
        }

        folder = dir.parent();
    }

    Ok(())
}

/* each saved blob, streamed from one git process, then moved into place */
pub async fn write_blobs(store: &GitEnv, root: &Path, items: &[(String, Entry)]) -> io::Result<()> {
    if items.is_empty() {
        return Ok(());
    }

    let mut git = command(Tool::Git, &store.work_tree, &["cat-file", "--batch"]);

    git.env("GIT_DIR", &store.git_dir).stdin(Stdio::piped());

    let mut child = git.spawn()?;
    let group = child.id();
    let wanted: String = items
        .iter()
        .map(|(_, entry)| format!("{}\n", entry.oid))
        .collect();
    let (Some(mut stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        return Err(io::Error::other("cat-file has no pipes"));
    };

    tokio::spawn(async move { stdin.write_all(wanted.as_bytes()).await });

    let mut reader = BufReader::new(stdout);
    let copied = tokio::time::timeout(WRITE_BUDGET, async {
        for (path, entry) in items {
            copy_one(&mut reader, root, path, entry).await?;
        }

        Ok::<(), io::Error>(())
    })
    .await;

    kill_group(group);

    let _ = child.wait().await;

    copied.map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "writing saved files timed out"))?
}

async fn copy_one(
    reader: &mut BufReader<tokio::process::ChildStdout>,
    root: &Path,
    path: &str,
    entry: &Entry,
) -> io::Result<()> {
    let mut header = String::new();

    reader.read_line(&mut header).await?;

    let size = header
        .split_whitespace()
        .nth(2)
        .and_then(|size| size.parse::<usize>().ok())
        .ok_or_else(|| {
            io::Error::other(format!("no saved content for {path}: {}", header.trim()))
        })?;
    let mut content = Vec::with_capacity(size.min(FIRST_ALLOCATION));

    (&mut *reader)
        .take(size as u64)
        .read_to_end(&mut content)
        .await?;
    reader.read_u8().await?;

    let target = safe_target(root, path)?;

    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }

    place(&target, &content, &entry.mode)
}

fn place(target: &Path, content: &[u8], mode: &str) -> io::Result<()> {
    let mut name = target.file_name().unwrap_or_default().to_os_string();

    name.push(".zenro-restore");

    let temp = target.with_file_name(name);

    if mode == SYMLINK_MODE {
        let link = String::from_utf8_lossy(content).into_owned();

        let _ = std::fs::remove_file(&temp);
        symlink(link, &temp)?;
    } else {
        std::fs::write(&temp, content)?;
        std::fs::set_permissions(
            &temp,
            std::fs::Permissions::from_mode(if mode == "100755" {
                EXEC_MODE
            } else {
                FILE_MODE
            }),
        )?;
    }

    std::fs::rename(&temp, target)
}
