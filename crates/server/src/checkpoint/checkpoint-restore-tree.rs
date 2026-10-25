use std::collections::{HashMap, HashSet};
use std::path::Path;

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::git::command::ToolError;

const CHUNK: usize = 100;
/* the content that stands for "not a plain file" in a comparison */
pub const NOT_PLAIN: &str = "not-a-plain-file";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub access_mode: Option<u32>,
    pub mode: String,
    pub oid: String,
}

/* what each path was in a saved tree; absent paths are left out */
pub async fn entries(
    store: &GitEnv,
    tree: &str,
    paths: &[String],
    deadline: Deadline,
) -> Result<HashMap<String, Entry>, ToolError> {
    let mut found = HashMap::new();

    for chunk in paths.chunks(CHUNK) {
        let mut args = vec!["--literal-pathspecs", "ls-tree", "-r", "-z", tree, "--"];

        args.extend(chunk.iter().map(String::as_str));

        let out = store.ok(&args, None, deadline).await?;

        for record in out
            .split(|byte| *byte == 0)
            .filter(|record| !record.is_empty())
        {
            let text = std::str::from_utf8(record)
                .map_err(|_| ToolError::Failed("saved file names are not utf-8".to_owned()))?;

            if let Some((meta, path)) = text.split_once('\t') {
                let mut parts = meta.split(' ');
                let (Some(mode), Some(_kind), Some(oid)) =
                    (parts.next(), parts.next(), parts.next())
                else {
                    continue;
                };

                found.insert(
                    path.to_owned(),
                    Entry {
                        access_mode: None,
                        mode: mode.to_owned(),
                        oid: oid.to_owned(),
                    },
                );
            }
        }
    }

    Ok(found)
}

/* ids the store (or the checkout it borrows from) no longer holds */
pub async fn missing_objects(
    store: &GitEnv,
    oids: &HashSet<String>,
    deadline: Deadline,
) -> Result<HashSet<String>, ToolError> {
    if oids.is_empty() {
        return Ok(HashSet::new());
    }

    let ids: Vec<&str> = oids.iter().map(String::as_str).collect();
    let input = format!("{}\n", ids.join("\n")).into_bytes();
    let out = store
        .ok(
            &["cat-file", "--batch-check=%(objectname) %(objecttype)"],
            Some(input),
            deadline,
        )
        .await?;
    let text = String::from_utf8_lossy(&out);
    let present: HashSet<&str> = text
        .lines()
        .filter(|line| line.ends_with(" blob"))
        .filter_map(|line| line.split(' ').next())
        .collect();

    Ok(oids
        .iter()
        .filter(|oid| !present.contains(oid.as_str()))
        .cloned()
        .collect())
}

/* hashes the way a snapshot would; None when the file is not there */
pub async fn current_oids(
    work: &GitEnv,
    root: &Path,
    paths: &[String],
    deadline: Deadline,
) -> Result<HashMap<String, Option<String>>, ToolError> {
    let mut now = HashMap::new();
    let mut plain = Vec::new();

    for path in paths {
        match std::fs::symlink_metadata(root.join(path)) {
            Err(_) => {
                now.insert(path.clone(), None);
            }
            Ok(meta) if meta.is_file() => plain.push(path.clone()),
            Ok(_) => {
                now.insert(path.clone(), Some(NOT_PLAIN.to_owned()));
            }
        }
    }

    if plain.is_empty() {
        return Ok(now);
    }

    let input = format!("{}\n", plain.join("\n")).into_bytes();
    let out = work
        .ok(&["hash-object", "--stdin-paths"], Some(input), deadline)
        .await?;
    let hashed = String::from_utf8_lossy(&out);

    for (path, oid) in plain.iter().zip(hashed.lines()) {
        now.insert(path.clone(), Some(oid.to_owned()));
    }

    Ok(now)
}
