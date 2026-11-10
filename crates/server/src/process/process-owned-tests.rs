use super::*;
use crate::store::handle::Store;

async fn store() -> (Store, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.db")).await.unwrap();

    (store, dir)
}

fn identities(rows: &[OwnedProcess]) -> Vec<(u32, &str)> {
    rows.iter()
        .map(|row| (row.process_group, row.start_marker.as_str()))
        .collect()
}

#[tokio::test]
async fn a_recorded_shell_group_is_listed_for_the_boot_sweep_until_forgotten() {
    let (store, _dir) = store().await;

    store
        .write(|tx| record_owned(tx, 4242, "started 1", &Owner::Terminal))
        .await
        .unwrap();

    let listed = store.read(|conn| owned_processes(conn)).await.unwrap();

    assert_eq!(identities(&listed), [(4242, "started 1")]);
    assert_eq!(listed[0].owner, Owner::Terminal);

    store
        .write(|tx| forget_owned(tx, 4242, "started 1"))
        .await
        .unwrap();

    assert!(
        store
            .read(|conn| owned_processes(conn))
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn forgetting_with_another_start_time_keeps_the_row_of_a_reused_group_id() {
    let (store, _dir) = store().await;

    store
        .write(|tx| record_owned(tx, 4242, "new owner", &Owner::Terminal))
        .await
        .unwrap();
    store
        .write(|tx| forget_owned(tx, 4242, "old owner"))
        .await
        .unwrap();

    let listed = store.read(|conn| owned_processes(conn)).await.unwrap();

    assert_eq!(listed.len(), 1);
}

#[tokio::test]
async fn a_second_record_of_the_same_process_keeps_the_first_owner() {
    let (store, _dir) = store().await;
    let shared = Owner::Shared("codex".to_owned());

    store
        .write(move |tx| {
            record_owned(tx, 4242, "started 1", &shared)?;
            record_owned(tx, 4242, "started 1", &Owner::Terminal)
        })
        .await
        .unwrap();

    let listed = store.read(|conn| owned_processes(conn)).await.unwrap();

    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].owner, Owner::Shared("codex".to_owned()));
}

#[tokio::test]
async fn the_table_refuses_a_row_that_proves_nothing() {
    let (store, _dir) = store().await;

    for (group, marker) in [(1, "started 1"), (4242, "")] {
        let refused = store
            .write(move |tx| record_owned(tx, group, marker, &Owner::Terminal))
            .await;

        assert!(refused.is_err(), "group {group} marker {marker:?} was kept");
    }
}

#[test]
fn only_terminal_shells_skip_the_member_check() {
    assert!(!Owner::Terminal.confirms_members());
    assert!(Owner::Shared("codex".to_owned()).confirms_members());
    assert!(Owner::Script("run".to_owned()).confirms_members());
    assert_eq!(
        Owner::Shared("codex update".to_owned()).label(),
        "shared codex update server"
    );
}
