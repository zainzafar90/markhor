use std::time::Duration;

use markhor_contract::ids::ProjectId;

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::store::ProjectStore;
use crate::checkpoint::summary::summarize;

#[tokio::test]
async fn non_utf8_tree_names_cannot_become_different_summary_paths() {
    let dir = tempfile::tempdir().unwrap();
    let store = ProjectStore::new(dir.path(), ProjectId::new_v7());

    std::fs::create_dir_all(dir.path().join("objects")).unwrap();
    store
        .prepare(&dir.path().join("objects"), &dir.path().join("absent"))
        .unwrap();

    let env = GitEnv::bare(store.dir());
    let deadline = Deadline::after(Duration::from_secs(5));
    let empty = env
        .ok(&["mktree"], Some(Vec::new()), deadline)
        .await
        .unwrap();
    let oid = env
        .ok(
            &["hash-object", "-w", "--stdin"],
            Some(b"agent".to_vec()),
            deadline,
        )
        .await
        .unwrap();
    let mut record = format!(
        "100644 blob {}\tbad-",
        String::from_utf8(oid).unwrap().trim()
    )
    .into_bytes();

    record.extend_from_slice(b"\xff.txt\0");

    let tree = env
        .ok(&["mktree", "-z"], Some(record), deadline)
        .await
        .unwrap();
    let result = summarize(
        &env,
        String::from_utf8(empty).unwrap().trim(),
        String::from_utf8(tree).unwrap().trim(),
        deadline,
    )
    .await;

    assert!(
        result.is_err(),
        "a replacement character would name another file"
    );
}
