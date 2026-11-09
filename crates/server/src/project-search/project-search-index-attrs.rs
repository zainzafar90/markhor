use std::collections::HashSet;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::git::command::{Tool, command, kill_group, spawn_command};
use crate::project_search::index_list::ListFailed;

const ATTR_LIMIT: Duration = Duration::from_secs(30);
const MAX_ATTR_BYTES: usize = 64 * 1024 * 1024;

fn has_attributes(names: &[Vec<u8>]) -> bool {
    names
        .iter()
        .any(|name| name == b".gitattributes" || name.ends_with(b"/.gitattributes"))
}

fn unset_paths(stdout: &[u8]) -> HashSet<&[u8]> {
    let mut fields = stdout.split(|byte| *byte == 0);
    let mut unset = HashSet::new();

    while let (Some(path), Some(_attribute), Some(value)) =
        (fields.next(), fields.next(), fields.next())
    {
        if value == b"unset" {
            unset.insert(path);
        }
    }

    unset
}

async fn check_attr(root: &Path, names: &[Vec<u8>]) -> Result<Vec<u8>, ListFailed> {
    let mut check = command(Tool::Git, root, &["check-attr", "-z", "--stdin", "diff"]);

    check.stdin(Stdio::piped());

    let mut child = spawn_command(Tool::Git, check)?;
    let group = child.id();
    let mut stdin = child.stdin.take();
    let mut pipe = child.stdout.take();
    let joined: Vec<u8> = names
        .iter()
        .flat_map(|name| name.iter().copied().chain([0]))
        .collect();
    let work = async {
        let write = async {
            if let Some(mut input) = stdin.take() {
                input
                    .write_all(&joined)
                    .await
                    .map_err(|error| ListFailed::Tool(format!("cannot ask git: {error}")))?;
            }

            Ok::<(), ListFailed>(())
        };
        let read = async {
            let mut out = Vec::new();

            if let Some(output) = pipe.take() {
                output
                    .take(MAX_ATTR_BYTES as u64 + 1)
                    .read_to_end(&mut out)
                    .await
                    .map_err(|error| ListFailed::Tool(format!("cannot read git: {error}")))?;
            }

            Ok::<Vec<u8>, ListFailed>(out)
        };
        let (written, read) = tokio::join!(write, read);

        written?;

        let out = read?;

        if out.len() > MAX_ATTR_BYTES {
            return Err(ListFailed::TooLarge);
        }

        Ok(out)
    };

    match tokio::time::timeout(ATTR_LIMIT, work).await {
        Ok(result) => {
            child
                .wait()
                .await
                .map_err(|error| ListFailed::Tool(format!("git did not finish: {error}")))?;

            result
        }
        Err(_) => {
            kill_group(group);

            Err(ListFailed::TimedOut)
        }
    }
}

/* skipped unless a .gitattributes is listed */
pub async fn without_binary_attributes(
    root: &Path,
    names: Vec<Vec<u8>>,
) -> Result<Vec<Vec<u8>>, ListFailed> {
    if !has_attributes(&names) {
        return Ok(names);
    }

    let out = check_attr(root, &names).await?;
    let skipped = unset_paths(&out);

    Ok(names
        .iter()
        .filter(|name| !skipped.contains(name.as_slice()))
        .cloned()
        .collect())
}

#[cfg(test)]
#[path = "project-search-index-attrs-tests.rs"]
mod tests;
