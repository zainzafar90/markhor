#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::time::{Duration, Instant};

use markhor_contract::harness::Harness;
use markhor_contract::ids::AccountId;

use super::config_dir;
use crate::account::store::{AccountRow, insert};
use crate::store::handle::Store;

async fn store_with(account: Option<&AccountRow>) -> (Store, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.sqlite3"))
        .await
        .unwrap();

    if let Some(row) = account {
        let row = row.clone();

        store.write(move |tx| insert(tx, &row)).await.unwrap();
    }

    (store, dir)
}

fn row() -> AccountRow {
    AccountRow {
        account_id: AccountId::new_v7(),
        harness: Harness::Claude,
        label: "Work".to_owned(),
        folder: "/accounts/work".to_owned(),
        created_at: "2026-10-26T00:00:00.000Z".to_owned(),
    }
}

#[tokio::test]
async fn no_account_means_no_folder_and_no_row_read() {
    let (store, _dir) = store_with(None).await;
    let found = store.read(|conn| config_dir(conn, None)).await.unwrap();

    assert_eq!(found, None);
}

#[tokio::test]
async fn an_accounts_folder_is_its_stored_path_and_a_missing_row_is_an_error() {
    let account = row();
    let (store, _dir) = store_with(Some(&account)).await;
    let id = account.account_id;
    let found = store.read(move |conn| config_dir(conn, Some(id))).await;
    let missing = store
        .read(|conn| config_dir(conn, Some(AccountId::new_v7())))
        .await;

    assert_eq!(found.unwrap(), Some("/accounts/work".into()));
    assert!(missing.is_err());
}

/* the spec's spawn budget: one row read, no more than a millisecond */
#[tokio::test]
async fn an_accounts_folder_lookup_at_claim_costs_under_a_millisecond() {
    let account = row();
    let (store, _dir) = store_with(Some(&account)).await;
    let id = account.account_id;
    let mut samples = Vec::new();

    for _ in 0..300 {
        let started = Instant::now();

        store
            .read(move |conn| config_dir(conn, Some(id)))
            .await
            .unwrap();
        samples.push(started.elapsed());
    }

    samples.sort();

    let p95 = samples[samples.len() * 95 / 100];

    assert!(p95 < Duration::from_millis(1), "p95 was {p95:?}");
}
