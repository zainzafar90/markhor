use std::collections::{HashMap, HashSet};
use std::path::Path;

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::restore_names::Names;
use crate::git::command::ToolError;

const CHUNK: usize = 100;
pub const NOT_PLAIN: &str = "not-a-plain-file";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub access_mode: Option<u32>,
    pub mode: String,
    pub oid: String,
}

/* absent paths are left out; keys are the shown names */
pub async fn entries(
    store: &GitEnv,
    tree: &str,
    (paths, names): (&[String], &Names),
    deadline: Deadline,
) -> Result<HashMap<String, Entry>, ToolError> {
    let mut found = HashMap::new();

    for chunk in paths.chunks(CHUNK) {
        let args = ["--literal-pathspecs", "ls-tree", "-r", "-z", tree, "--"];
        let raw: Vec<Vec<u8>> = chunk
            .iter()
            .map(|path| names.bytes(path).to_vec())
            .collect();
        let out = store.ok_raw(&args, &raw, None, deadline).await?;

        for record in out
            .split(|byte| *byte == 0)
            .filter(|record| !record.is_empty())
        {
            if let Some((entry, path)) = parse_record(record, (chunk, names))? {
                found.insert(path, entry);
            }
        }
    }

    Ok(found)
}

/* a name that is not utf-8 must be one we asked for */
fn parse_record(
    record: &[u8],
    (asked, names): (&[String], &Names),
) -> Result<Option<(Entry, String)>, ToolError> {
    let Some(tab) = record.iter().position(|byte| *byte == b'\t') else {
        return Ok(None);
    };
    let meta = std::str::from_utf8(&record[..tab])
        .map_err(|_| ToolError::Failed("saved file modes are not utf-8".to_owned()))?;
    let path = &record[tab + 1..];
    let shown = match std::str::from_utf8(path) {
        Ok(text) => text.to_owned(),
        Err(_) => asked
            .iter()
            .find(|shown| names.bytes(shown) == path)
            .cloned()
            .ok_or_else(|| ToolError::Failed("saved file names are not utf-8".to_owned()))?,
    };
    let mut parts = meta.split(' ');
    let (Some(mode), Some(_kind), Some(oid)) = (parts.next(), parts.next(), parts.next()) else {
        return Ok(None);
    };
    let entry = Entry {
        access_mode: None,
        mode: mode.to_owned(),
        oid: oid.to_owned(),
    };

    Ok(Some((entry, shown)))
}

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

/* hashes like a snapshot; None if file absent */
pub async fn current_oids(
    work: &GitEnv,
    root: &Path,
    (paths, names): (&[String], &Names),
    deadline: Deadline,
) -> Result<HashMap<String, Option<String>>, ToolError> {
    let mut now = HashMap::new();
    let mut plain = Vec::new();

    for path in paths {
        match std::fs::symlink_metadata(root.join(names.os(path))) {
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

    let input: Vec<u8> = plain
        .iter()
        .flat_map(|path| [names.bytes(path), b"\n"].concat())
        .collect();
    let out = work
        .ok(&["hash-object", "--stdin-paths"], Some(input), deadline)
        .await?;
    let hashed = String::from_utf8_lossy(&out);

    for (path, oid) in plain.iter().zip(hashed.lines()) {
        now.insert(path.clone(), Some(oid.to_owned()));
    }

    Ok(now)
}
