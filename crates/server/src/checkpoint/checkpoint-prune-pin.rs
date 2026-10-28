use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::store::ProjectStore;
use crate::git::command::ToolError;
use crate::op_error::OpError;

pub const SWEEP_BUDGET: Duration = Duration::from_secs(600);
const PRUNE_EVERY: Duration = Duration::from_secs(24 * 60 * 60);
const MARKER: &str = "pruned-at";

/* each chat index, as a tree; one that cannot be read is dropped and reseeded */
pub async fn index_trees(store: &ProjectStore) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(store.dir().join("index")) else {
        return Vec::new();
    };
    let mut trees = Vec::new();

    for entry in entries.flatten() {
        let env = GitEnv::new(store.dir(), store.dir(), &entry.path());

        match env
            .ok(&["write-tree"], None, Deadline::after(SWEEP_BUDGET))
            .await
        {
            Ok(out) => trees.push(String::from_utf8_lossy(&out).trim().to_owned()),
            Err(error) => {
                tracing::warn!(%error, "checkpoint index unreadable; it will be rebuilt");

                let _ = std::fs::remove_file(entry.path());
            }
        }
    }

    trees
}

pub async fn pin_refs(
    env: &GitEnv,
    trees: &[String],
    verb: &str,
    deadline: Deadline,
) -> Result<(), ToolError> {
    let lines: String = trees
        .iter()
        .enumerate()
        .map(|(at, tree)| match verb {
            "update" => format!("update refs/keep/{at} {tree}\n"),
            _ => format!("delete refs/keep/{at}\n"),
        })
        .collect();

    env.ok(
        &["update-ref", "--stdin"],
        Some(lines.into_bytes()),
        deadline,
    )
    .await
    .map(|_| ())
}

/* pins a crashed sweep left behind would hold dropped objects forever */
pub async fn clear_pins(env: &GitEnv, deadline: Deadline) -> Result<(), ToolError> {
    let args = ["for-each-ref", "--format=%(refname)", "refs/keep/"];
    let listed = env.ok(&args, None, deadline).await?;
    let lines: String = String::from_utf8_lossy(&listed)
        .lines()
        .filter(|name| !name.is_empty())
        .map(|name| format!("delete {name}\n"))
        .collect();

    if lines.is_empty() {
        return Ok(());
    }

    env.ok(
        &["update-ref", "--stdin"],
        Some(lines.into_bytes()),
        deadline,
    )
    .await
    .map(|_| ())
}

pub fn unreachable(error: ToolError) -> OpError {
    OpError::Persistence(format!("checkpoint sweep: {error}"))
}

/* a store with no marker is new; start its day now */
pub fn due(store: &ProjectStore) -> bool {
    let marker = marker(store);

    match std::fs::metadata(&marker).and_then(|meta| meta.modified()) {
        Ok(at) => SystemTime::now()
            .duration_since(at)
            .is_ok_and(|age| age >= PRUNE_EVERY),
        Err(_) => {
            touch_marker(store);

            false
        }
    }
}

pub fn marker(store: &ProjectStore) -> PathBuf {
    store.dir().join(MARKER)
}

pub fn touch_marker(store: &ProjectStore) {
    if let Err(error) = std::fs::write(marker(store), b"") {
        tracing::warn!(%error, "checkpoint prune marker not written");
    }
}
