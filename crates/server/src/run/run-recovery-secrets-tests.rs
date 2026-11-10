use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use super::RecoverySecrets;
use crate::secrets::mask_fields::agent_secrets;

#[tokio::test]
async fn runs_of_one_project_share_one_lookup() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = calls.clone();
    let secrets = RecoverySecrets::new(
        Box::new(move |_| {
            counted.fetch_add(1, Ordering::SeqCst);

            Box::pin(async { Ok(agent_secrets(&["ghp_fake0123456789".to_owned()])) })
        }),
        Duration::from_secs(5),
    );

    let (a, b) = tokio::join!(secrets.of("/p"), secrets.of("/p"));
    let other = secrets.of("/q").await;

    assert!(a.is_ok() && b.is_ok() && other.is_ok());
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[tokio::test(start_paused = true)]
async fn a_lookup_past_the_budget_fails_closed() {
    let secrets = RecoverySecrets::new(
        Box::new(|_| Box::pin(std::future::pending())),
        Duration::from_secs(30),
    );

    assert!(secrets.of("/p").await.is_err());
}
