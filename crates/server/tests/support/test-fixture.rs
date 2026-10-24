use std::path::PathBuf;

use serde_json::Value;

pub fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../contract/fixtures")
}

pub fn fixture(name: &str) -> Value {
    let path = fixtures_dir().join(format!("{name}.json"));

    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

pub fn copy_from(target: &mut Value, source: &Value, pointers: &[&str]) {
    for pointer in pointers {
        *target.pointer_mut(pointer).unwrap() = source.pointer(pointer).unwrap().clone();
    }
}

pub fn sorted_keys(value: &Value) -> Vec<String> {
    let mut keys: Vec<String> = value.as_object().unwrap().keys().cloned().collect();

    keys.sort();

    keys
}

/* integrator: workspace server work removes these */
pub const NOT_EMITTED_YET: &[&str] = &[
    "conversation.archived",
    "conversation.unarchived",
    "project.created",
    "project.updated",
    "project.removed",
    "worktree.created",
    "worktree.state_changed",
    "worktree.published",
];
