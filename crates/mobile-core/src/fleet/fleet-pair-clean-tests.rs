use std::os::unix::fs::PermissionsExt;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use crate::fleet::fleet_kit::{ENV_A, Vaults, open, pair_server};

#[tokio::test(flavor = "multi_thread")]
async fn a_folder_that_cannot_be_cleaned_refuses_before_the_code_is_spent() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let fleet = open(dir.path(), &vaults);
    let server = pair_server(ENV_A, true).await;

    std::fs::write(dir.path().join("chat-blocks.json"), "{}").unwrap();
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o555)).unwrap();

    let refused = fleet.pair_claim(server.link("code")).await;

    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o755)).unwrap();

    assert!(refused.is_err());
    assert_eq!(
        server.claims.load(Ordering::SeqCst),
        0,
        "the code was spent"
    );
}
