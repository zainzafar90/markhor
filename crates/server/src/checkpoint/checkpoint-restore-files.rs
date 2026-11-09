use std::ffi::OsStr;
use std::io;
use std::path::Path;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

use crate::checkpoint::git::GitEnv;
use crate::checkpoint::restore_names::Names;
use crate::checkpoint::restore_place::place;
use crate::checkpoint::restore_tree::Entry;
use crate::files::write_facts::Facts;
use crate::files::write_flush::sync_folders;
use crate::files::write_path::{Located, locate};
use crate::git::command::kill_group;

const WRITE_BUDGET: Duration = Duration::from_secs(60);
/* a lying header cannot make us allocate more */
const FIRST_ALLOCATION: usize = 1024 * 1024;

pub fn existing<R: AsRef<OsStr> + ?Sized>(
    root: &Path,
    relative: &R,
) -> io::Result<Option<(Located, Facts)>> {
    let located = match locate(root, relative, false) {
        Ok(located) => located,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };

    Ok(located
        .dir
        .facts(&located.name)?
        .map(|facts| (located, facts)))
}

/* blobs streamed from one git process, then moved */
pub async fn write_blobs(
    store: &GitEnv,
    root: &Path,
    (items, names): (&[(String, Entry)], &Names),
) -> io::Result<()> {
    if items.is_empty() {
        return Ok(());
    }

    let mut child = store
        .spawn(&["cat-file", "--batch"], true)
        .map_err(|error| io::Error::other(error.to_string()))?;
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
            copy_one(&mut reader, root, (path, names), entry).await?;
        }

        Ok::<(), io::Error>(())
    })
    .await;

    kill_group(group);

    child.wait().await?;

    copied
        .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "writing saved files timed out"))??;

    let placed: Vec<&OsStr> = items.iter().map(|(path, _)| names.os(path)).collect();

    sync_folders(root, &placed)
}

async fn copy_one(
    reader: &mut BufReader<tokio::process::ChildStdout>,
    root: &Path,
    (path, names): (&str, &Names),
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

    place(&locate(root, names.os(path), true)?, &content, entry)
}

#[cfg(test)]
#[path = "checkpoint-restore-files-tests.rs"]
mod tests;
