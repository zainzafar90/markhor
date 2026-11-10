use std::os::unix::fs::PermissionsExt;

use super::approvals::revoke;
use super::env_tests::{WAIT, bare, data, project};
use super::project_env::project_env_with;

const OP_ENV: &str = r#"{"env":{"TOKEN":"op://Dev/Github/token"}}"#;

#[tokio::test]
async fn an_unapproved_map_never_runs_op_and_lists_the_names() {
    let (dir, root, op) = bare(OP_ENV, "touch ran; printf x");
    let error = project_env_with(&root, Some(&data(&dir)), &op, WAIT)
        .await
        .unwrap_err()
        .to_string();

    assert!(error.contains("TOKEN") && error.contains("op://Dev/Github/token"));
    assert!(error.contains("markhor project-env approve"));
    assert!(!std::path::Path::new(&root).join("ran").exists());
    assert!(!std::path::Path::new("ran").exists());
}

#[tokio::test]
async fn editing_one_reference_unapproves_it() {
    let (dir, root, op) = project(OP_ENV, "printf x");
    let edited = r#"{"env":{"TOKEN":"op://Dev/Other/token"}}"#;

    std::fs::write(std::path::Path::new(&root).join("markhor.json"), edited).unwrap();
    assert!(
        project_env_with(&root, Some(&data(&dir)), &op, WAIT)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn another_project_with_the_same_map_is_not_approved() {
    let (dir, _root, op) = project(OP_ENV, "printf x");
    let (_other, other_root, _) = bare(OP_ENV, "printf x");

    assert!(
        project_env_with(&other_root, Some(&data(&dir)), &op, WAIT)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn revoking_blocks_again() {
    let (dir, root, op) = project(OP_ENV, "printf x");

    assert!(
        project_env_with(&root, Some(&data(&dir)), &op, WAIT)
            .await
            .is_ok()
    );
    assert!(revoke(&data(&dir), &root).unwrap());
    assert!(
        project_env_with(&root, Some(&data(&dir)), &op, WAIT)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn a_corrupt_or_open_approvals_file_fails_closed() {
    let (dir, root, op) = project(OP_ENV, "touch ran; printf x");
    let file = data(&dir).join("project-env-approvals.json");

    std::fs::write(&file, "{not json").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();

    let corrupt = project_env_with(&root, Some(&data(&dir)), &op, WAIT)
        .await
        .unwrap_err();

    assert!(corrupt.to_string().contains("approvals unavailable"));
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(
        project_env_with(&root, Some(&data(&dir)), &op, WAIT)
            .await
            .is_err()
    );
    assert!(!std::path::Path::new(&root).join("ran").exists());
}
