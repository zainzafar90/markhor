#![allow(clippy::unwrap_used)]

use std::time::Duration;

use super::*;

fn key(url: &str, folder: &str) -> CloneKey {
    CloneKey {
        url: url.to_owned(),
        path: PathBuf::from(format!("/clone-claim/{folder}")),
    }
}

const URL: &str = "https://example.com/a/site.git";

#[tokio::test]
async fn a_retry_with_the_same_request_waits_for_the_first() {
    let id = ProjectId::new_v7();
    let first = claim_clone(id, key(URL, "site")).await.unwrap();
    let waiting =
        tokio::time::timeout(Duration::from_millis(50), claim_clone(id, key(URL, "site"))).await;

    assert!(waiting.is_err(), "joined while the first clone ran");

    drop(first);

    let second =
        tokio::time::timeout(Duration::from_secs(5), claim_clone(id, key(URL, "site"))).await;

    assert!(matches!(second, Ok(Ok(_))), "never got its turn");
}

#[tokio::test]
async fn the_same_id_with_another_url_or_folder_conflicts_at_once() {
    let id = ProjectId::new_v7();
    let first = claim_clone(id, key(URL, "site")).await.unwrap();

    for other in [
        key("https://example.com/b/site.git", "site"),
        key(URL, "elsewhere"),
    ] {
        let refused = tokio::time::timeout(Duration::from_secs(5), claim_clone(id, other)).await;

        assert!(
            matches!(refused, Ok(Err(ref error)) if error.code() == ErrorCode::ProjectIdConflict),
            "{refused:?}"
        );
    }

    drop(first);

    assert!(!claims().contains_key(&id), "an idle claim stays in memory");
}

#[tokio::test]
async fn a_waiter_that_gives_up_leaves_no_claim_behind() {
    let id = ProjectId::new_v7();
    let first = claim_clone(id, key(URL, "site")).await.unwrap();
    let gave_up =
        tokio::time::timeout(Duration::from_millis(50), claim_clone(id, key(URL, "site"))).await;

    assert!(gave_up.is_err());

    drop(first);

    assert!(!claims().contains_key(&id), "a waiter's claim leaked");
}

#[tokio::test]
async fn other_ids_do_not_wait() {
    let _held = claim_clone(ProjectId::new_v7(), key(URL, "a"))
        .await
        .unwrap();
    let other = tokio::time::timeout(
        Duration::from_secs(5),
        claim_clone(ProjectId::new_v7(), key(URL, "b")),
    )
    .await;

    assert!(matches!(other, Ok(Ok(_))));
}

#[tokio::test]
async fn cancel_ends_waiters_and_returns_once_the_holder_leaves() {
    let id = ProjectId::new_v7();
    let mut first = claim_clone(id, key(URL, "site")).await.unwrap();
    let waiter = tokio::spawn(claim_clone(id, key(URL, "site")));
    let cancel = tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(50)).await;
        cancel_clone(id).await;
    });
    let ended = tokio::time::timeout(Duration::from_secs(5), first.cancelled()).await;

    assert!(matches!(ended, Ok(ref error) if error.code() == ErrorCode::CloneCancelled));

    let waited = tokio::time::timeout(Duration::from_secs(5), waiter).await;

    assert!(
        matches!(waited, Ok(Ok(Err(ref error))) if error.code() == ErrorCode::CloneCancelled),
        "{waited:?}"
    );
    assert!(!cancel.is_finished(), "cancel returned before cleanup");

    drop(first);
    tokio::time::timeout(Duration::from_secs(5), cancel)
        .await
        .unwrap()
        .unwrap();
}
