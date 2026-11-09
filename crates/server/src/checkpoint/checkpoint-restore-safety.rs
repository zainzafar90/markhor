use std::collections::HashMap;
use std::io::{self, Read};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use futures::future::try_join_all;
use uuid::Uuid;

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::restore_files::existing;
use crate::checkpoint::restore_names::Names;
use crate::checkpoint::store::ProjectStore;
use crate::files::write_facts::Kind;
use crate::git::command::ToolError;

/* bounds files held in memory at once */
const HASH_AT_ONCE: usize = 8;

pub struct Safety {
    pub tree: String,
    pub modes: HashMap<String, u32>,
}

struct Entry {
    mode: &'static str,
    path: String,
    bytes: Vec<u8>,
}

pub async fn save_selected(
    store: &ProjectStore,
    root: &Path,
    named: (&[String], &Names),
    deadline: Deadline,
) -> Result<Safety, ToolError> {
    let index = store
        .dir()
        .join("tmp")
        .join(format!("safety-{}", Uuid::now_v7()));
    let env = GitEnv::new(store.dir(), root, &index);
    let saved = save_tree(&env, root, named, deadline).await;

    match std::fs::remove_file(index) {
        Ok(()) => saved,
        Err(error) if error.kind() == io::ErrorKind::NotFound => saved,
        Err(error) => Err(ToolError::Failed(format!(
            "safety index cleanup failed: {error}"
        ))),
    }
}

async fn save_tree(
    env: &GitEnv,
    root: &Path,
    (paths, names): (&[String], &Names),
    deadline: Deadline,
) -> Result<Safety, ToolError> {
    env.ok(&["read-tree", "--empty"], None, deadline).await?;

    let mut records = Vec::new();
    let mut modes = HashMap::new();

    for chunk in paths.chunks(HASH_AT_ONCE) {
        let mut entries = Vec::new();

        for path in chunk {
            entries.extend(read_entry(root, (path, names), &mut modes)?);
        }

        let hashes = entries
            .iter()
            .map(|entry| hash(env, &entry.bytes, deadline));

        for (entry, oid) in entries.iter().zip(try_join_all(hashes).await?) {
            records.extend_from_slice(format!("{} {oid}\t", entry.mode).as_bytes());
            records.extend_from_slice(names.bytes(&entry.path));
            records.push(0);
        }
    }

    env.ok(
        &["update-index", "-z", "--index-info"],
        Some(records),
        deadline,
    )
    .await?;

    let tree = env.ok(&["write-tree"], None, deadline).await?;

    Ok(Safety {
        tree: String::from_utf8(tree).map_err(failed)?.trim().to_owned(),
        modes,
    })
}

async fn hash(env: &GitEnv, bytes: &[u8], deadline: Deadline) -> Result<String, ToolError> {
    let oid = env
        .ok(
            &["hash-object", "-w", "--no-filters", "--stdin"],
            Some(bytes.to_vec()),
            deadline,
        )
        .await?;

    Ok(std::str::from_utf8(&oid).map_err(failed)?.trim().to_owned())
}

/* none when the path is gone */
fn read_entry(
    root: &Path,
    (path, names): (&str, &Names),
    modes: &mut HashMap<String, u32>,
) -> Result<Option<Entry>, ToolError> {
    let Some((at, facts)) = existing(root, names.os(path)).map_err(failed)? else {
        return Ok(None);
    };
    let (mode, bytes) = if facts.kind == Kind::Symlink {
        (
            "120000",
            at.dir
                .read_link(&at.name)
                .map_err(failed)?
                .as_os_str()
                .as_bytes()
                .to_vec(),
        )
    } else if facts.kind == Kind::File {
        let mut file = at.dir.open_read(&at.name).map_err(failed)?;
        let mut bytes = Vec::new();

        file.read_to_end(&mut bytes).map_err(failed)?;

        let access = file.metadata().map_err(failed)?.permissions().mode() & 0o7777;

        modes.insert(path.to_owned(), access);

        let mode = if access & 0o111 != 0 {
            "100755"
        } else {
            "100644"
        };

        (mode, bytes)
    } else {
        return Err(failed("a selected path is not a file or symlink"));
    };

    Ok(Some(Entry {
        mode,
        path: path.to_owned(),
        bytes,
    }))
}

fn failed(error: impl std::fmt::Display) -> ToolError {
    ToolError::Failed(format!("cannot save selected files: {error}"))
}

#[cfg(test)]
#[path = "checkpoint-restore-safety-tests.rs"]
mod tests;
