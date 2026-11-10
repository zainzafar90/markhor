use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

use super::error::SecretError;
use super::read::{read_reference, resolve_env};
use super::reference::is_valid;

const SHORT: Duration = Duration::from_millis(300);
const LONG: Duration = Duration::from_secs(10);
const GOOD: &str = "op://Dev/Github/token";
const SECRET: &str = "s3cr3t-value-xyz";

fn fake_op(script: &str) -> (tempfile::TempDir, OsString) {
    let dir = tempfile::tempdir().expect("temp dir");
    let root = std::fs::canonicalize(dir.path()).expect("canonical");
    let path = root.join("op");

    std::fs::write(&path, format!("#!/bin/sh\n{script}\n")).expect("write");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).expect("chmod");

    (dir, path.into_os_string())
}

#[test]
fn reference_shape_is_strict() {
    assert!(is_valid("op://Dev/Github/token"));
    assert!(is_valid("op://My Vault/item-1/section/field_2"));
    for bad in [
        "",
        "op://",
        "op://a/b",
        "op://a/b/c/d/e",
        "http://a/b/c",
        "op://a//c",
        "op://a/b/$(id)",
        "op://a/b/c;x",
        "op://a/b/--flag\n",
        "op://a/b/../c",
    ] {
        assert!(!is_valid(bad), "{bad}");
    }
    assert!(!is_valid(&format!("op://a/b/{}", "x".repeat(600))));
}

#[tokio::test]
async fn resolves_only_references() {
    let (_dir, op) = fake_op(&format!("printf '%s' {SECRET}"));
    let env = vec![
        ("PLAIN".to_owned(), "keep".to_owned()),
        ("TOKEN".to_owned(), GOOD.to_owned()),
    ];
    let out = resolve_env(&op, env, LONG).await.expect("resolved");

    assert_eq!(out[0].1, "keep");
    assert_eq!(out[1], ("TOKEN".to_owned(), SECRET.to_owned()));
}

#[tokio::test]
async fn bad_reference_never_runs_op() {
    let (_dir, op) = fake_op("touch ran; exit 0");
    let error = read_reference(&op, "TOKEN", "op://a/b/$(id)", SHORT)
        .await
        .unwrap_err();

    assert_eq!(
        error,
        SecretError::BadReference {
            name: "TOKEN".into()
        }
    );
    assert!(!error.is_transient());
    assert!(!std::path::Path::new("ran").exists());
}

#[tokio::test]
async fn missing_cli_is_permanent() {
    let error = read_reference("/nonexistent/op".as_ref(), "TOKEN", GOOD, SHORT)
        .await
        .unwrap_err();

    assert_eq!(
        error,
        SecretError::NotInstalled {
            name: "TOKEN".into()
        }
    );
    assert!(!error.is_transient());
}

#[tokio::test]
async fn nonzero_exit_hides_value_and_stderr() {
    let (_dir, op) = fake_op(&format!("echo {SECRET}; echo {SECRET} >&2; exit 1"));
    let error = read_reference(&op, "TOKEN", GOOD, LONG).await.unwrap_err();
    let text = format!("{error} {error:?}");

    assert!(matches!(error, SecretError::Refused { .. }));
    assert!(text.contains("TOKEN") && !text.contains(SECRET));
}

#[tokio::test]
async fn timeout_is_transient() {
    let (_dir, op) = fake_op("sleep 5");
    let error = read_reference(&op, "TOKEN", GOOD, SHORT).await.unwrap_err();

    assert!(error.is_transient());
    assert!(error.to_string().contains("TOKEN"));
}

#[tokio::test]
async fn empty_output_is_refused() {
    let (_dir, op) = fake_op("printf ''");

    assert!(matches!(
        read_reference(&op, "TOKEN", GOOD, LONG).await,
        Err(SecretError::Unusable { .. })
    ));
}
