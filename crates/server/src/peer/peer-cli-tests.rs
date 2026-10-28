#![allow(clippy::unwrap_used)]

use super::*;
use crate::access::device_store::mint_device;

fn add(dir: &std::path::Path, name: &str, token: &std::path::Path) -> Result<String, String> {
    run_peer(PeerCommand::Add(PeerAddArgs {
        name: name.to_owned(),
        url: "http://mac:7420".to_owned(),
        token_file: Some(token.to_path_buf()),
        data_dir: Some(dir.to_path_buf()),
    }))
}

fn token_file(dir: &std::path::Path, text: &str) -> PathBuf {
    let path = dir.join("peer.token");

    std::fs::write(&path, text).unwrap();

    path
}

#[test]
fn a_banner_line_is_not_taken_as_the_token() {
    let dir = tempfile::tempdir().unwrap();
    let minted = mint_device(dir.path(), "hub").unwrap();

    for text in [
        "READY\n".to_owned(),
        format!("READY\n{}\n", minted.token),
        format!("{}\nWelcome to the box\n", minted.token),
    ] {
        let file = token_file(dir.path(), &text);
        let error = add(dir.path(), "mac", &file).unwrap_err();

        assert!(error.contains("token"), "{error}");
        assert!(!error.contains(&minted.token), "{error}");
    }

    assert!(load_peers(dir.path()).unwrap().is_empty());
}

#[test]
fn a_refused_add_names_the_unused_device_to_revoke() {
    let dir = tempfile::tempdir().unwrap();
    let minted = mint_device(dir.path(), "hub").unwrap();
    let file = token_file(dir.path(), &format!("{}\n", minted.token));
    let error = add(dir.path(), "Mac", &file).unwrap_err();

    assert!(
        error.contains(&format!("device revoke {}", minted.device_id)),
        "{error}"
    );
    assert!(!error.contains(&minted.token), "{error}");
    assert!(load_peers(dir.path()).unwrap().is_empty());
}

#[test]
fn a_clean_token_line_is_saved() {
    let dir = tempfile::tempdir().unwrap();
    let minted = mint_device(dir.path(), "hub").unwrap();
    let file = token_file(dir.path(), &format!("{}\n", minted.token));

    assert!(add(dir.path(), "mac", &file).is_ok());
    assert_eq!(load_peers(dir.path()).unwrap()[0].token, minted.token);
}
