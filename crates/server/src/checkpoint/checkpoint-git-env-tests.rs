use std::path::Path;
use std::process::Command;
use std::time::Duration;

use markhor_contract::ids::ProjectId;

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::store::ProjectStore;

#[tokio::test]
async fn inherited_git_overrides_cannot_redirect_private_objects() {
    let marker = "MARKHOR_CHECKPOINT_ENV_TEST";

    if let Some(root) = std::env::var_os(marker) {
        let root = Path::new(&root);
        let victim = ProjectStore::new(root, ProjectId::new_v7());
        let store = ProjectStore::new(root, ProjectId::new_v7());
        let objects = root.join("foreign-objects");

        std::fs::create_dir_all(&objects).unwrap();
        victim.prepare(&objects, &root.join("absent")).unwrap();
        store.prepare(&objects, &root.join("absent")).unwrap();

        let out = GitEnv::bare(store.dir())
            .ok(
                &["hash-object", "-w", "--stdin"],
                Some(b"private checkpoint bytes".to_vec()),
                Deadline::after(Duration::from_secs(5)),
            )
            .await
            .unwrap();
        let oid = String::from_utf8(out).unwrap();
        let oid = oid.trim();

        assert!(
            store
                .dir()
                .join("objects")
                .join(&oid[..2])
                .join(&oid[2..])
                .is_file()
        );
        assert_eq!(std::fs::read_dir(objects).unwrap().count(), 0);

        return;
    }

    let dir = tempfile::tempdir().unwrap();
    let status = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "checkpoint::git_env_tests::inherited_git_overrides_cannot_redirect_private_objects",
            "--nocapture",
        ])
        .env(marker, dir.path())
        .env("GIT_OBJECT_DIRECTORY", dir.path().join("foreign-objects"))
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", "core.bare")
        .env("GIT_CONFIG_VALUE_0", "true")
        .status()
        .unwrap();

    assert!(status.success());
}
