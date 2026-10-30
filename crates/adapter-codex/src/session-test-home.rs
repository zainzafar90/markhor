#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use markhor_contract::session_store::SessionQuery;

use crate::session_store::CodexSessions;

pub const CURRENT: &str = include_str!("../fixtures/rollout-codex-0.50.jsonl");
pub const ITEMS_ONLY: &str = include_str!("../fixtures/rollout-codex-items-only.jsonl");
pub const IDS: [&str; 3] = [
    "0199a1c6-3b3a-7c12-9f00-000000000001",
    "0199a1c6-3b3a-7c12-9f00-000000000002",
    "0199a1c6-3b3a-7c12-9f00-000000000003",
];

pub struct Home {
    pub _dir: tempfile::TempDir,
    pub root: PathBuf,
    pub project: PathBuf,
}

pub fn home() -> Home {
    let dir = tempfile::tempdir().unwrap();
    let base = fs::canonicalize(dir.path()).unwrap();
    let project = base.join("work").join("app");

    fs::create_dir_all(&project).unwrap();

    Home {
        root: base.join("codex"),
        project,
        _dir: dir,
    }
}

pub fn write_rollout(home: &Home, folder: &Path, id: &str, body: &str, age_secs: u64) -> PathBuf {
    let dir = home.root.join("sessions/2026/10/20");
    let path = dir.join(format!("rollout-2026-10-20T09-00-00-{id}.jsonl"));
    let text = body
        .replace("__CWD__", &folder.to_string_lossy())
        .replace("__ID__", id);

    fs::create_dir_all(&dir).unwrap();
    fs::write(&path, text).unwrap();
    File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(SystemTime::now() - Duration::from_secs(age_secs))
        .unwrap();

    path
}

pub fn query(home: &Home, limit: usize) -> SessionQuery {
    SessionQuery {
        folders: vec![home.project.clone()],
        limit,
        after: None,
        now_ms: 0,
    }
}

pub fn store(home: &Home) -> CodexSessions {
    CodexSessions {
        root: Some(home.root.clone()),
    }
}
