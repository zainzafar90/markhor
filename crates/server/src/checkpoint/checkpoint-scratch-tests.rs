use std::fs::File;
use std::time::SystemTime;

use markhor_contract::ids::{ConversationId, ProjectId};

use super::*;
use crate::checkpoint::scratch_expiry::{WATCHED, watch};
use crate::checkpoint::scratch_pin::claim;
use crate::sync::poison_lock::lock;

fn store(root: &Path) -> ProjectStore {
    ProjectStore::new(root, ProjectId::new_v7())
}

fn age(dir: &Path, by: Duration) {
    File::open(dir)
        .unwrap()
        .set_modified(SystemTime::now() - by)
        .unwrap();
}

/* a kept snapshot's directory */
fn made(store: &ProjectStore, chat: ConversationId) -> PathBuf {
    let scratch = Scratch::create(store, chat).unwrap();
    let dir = scratch.dir.clone();

    scratch.keep();

    dir
}

fn fill(dir: &Path, bytes: usize) {
    fs::write(dir.join("objects/blob"), vec![7u8; bytes]).unwrap();
}

#[test]
fn a_scratch_vanishes_unless_kept() {
    let root = tempfile::tempdir().unwrap();
    let store = store(root.path());
    let chat = ConversationId::new_v7();
    let dropped = Scratch::create(&store, chat).unwrap();
    let dropped_objects = dropped.objects();
    let kept = made(&store, chat);

    drop(dropped);

    assert!(!dropped_objects.exists());
    assert!(kept.join("objects/info/alternates").is_file());
    assert_eq!(kept_objects(&store, chat), [kept.join("objects")]);
}

#[test]
fn old_snapshots_go_but_the_newest_and_young_ones_stay() {
    let root = tempfile::tempdir().unwrap();
    let store = store(root.path());
    let chat = ConversationId::new_v7();
    let dirs: Vec<PathBuf> = (0..4).map(|_| made(&store, chat)).collect();

    /* names sort oldest first */
    for dir in &dirs[..2] {
        age(dir, GRACE * 2);
    }

    trim(&store.live_dir(chat), NEWEST_KEPT, GRACE);

    assert_eq!(kept_objects(&store, chat).len(), 2);

    for dir in &dirs[2..] {
        age(dir, GRACE * 2);
    }

    trim_all(&store, GRACE);

    assert!(!store.live_dir(chat).exists());
}

#[test]
fn no_more_than_the_cap_is_kept_however_young() {
    let root = tempfile::tempdir().unwrap();
    let store = store(root.path());
    let chat = ConversationId::new_v7();

    for _ in 0..MAX_KEPT + 4 {
        made(&store, chat);
    }

    assert_eq!(kept_objects(&store, chat).len(), MAX_KEPT);
}

#[test]
fn a_snapshot_being_read_survives_the_cap_and_the_clock() {
    let root = tempfile::tempdir().unwrap();
    let store = store(root.path());
    let chat = ConversationId::new_v7();
    let first = made(&store, chat);
    let reading = Pin::of(&first);

    for _ in 0..MAX_KEPT + 4 {
        made(&store, chat);
    }

    age(&first, GRACE * 2);
    trim_all(&store, Duration::ZERO);

    assert!(first.exists(), "a reader lost its snapshot");

    drop(reading);
    trim_all(&store, Duration::ZERO);

    assert!(!first.exists());
}

#[test]
fn the_project_budget_evicts_the_oldest_unpinned_and_refuses_what_cannot_fit() {
    let root = tempfile::tempdir().unwrap();
    let store = store(root.path());
    let (one, two) = (ConversationId::new_v7(), ConversationId::new_v7());
    let old = made(&store, one);
    let _reading = Pin::of(&old);
    let middle = made(&store, two);

    fill(&old, 400);
    fill(&middle, 400);

    let newest = Scratch::create(&store, two).unwrap();

    fill(&newest.dir, 400);

    assert!(newest.admit(&store, 1300), "one eviction makes room");
    assert!(old.exists() && !middle.exists(), "the pinned one stays");
    assert!(
        !newest.admit(&store, 100),
        "a snapshot over budget is refused"
    );
}

#[tokio::test]
async fn idle_snapshots_expire_without_another_read() {
    let root = tempfile::tempdir().unwrap();
    let store = store(root.path());
    let chat = ConversationId::new_v7();
    let dir = made(&store, chat);

    watch(&store, Duration::from_millis(20), Duration::ZERO);

    for _ in 0..100 {
        if !dir.exists() {
            break;
        }

        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    assert!(!dir.exists());
    assert!(!lock(&WATCHED).contains(store.dir()));
}

#[test]
fn a_snapshot_is_claimed_atomically_so_a_reader_never_pins_one_being_removed() {
    let root = tempfile::tempdir().unwrap();
    let store = store(root.path());
    let chat = ConversationId::new_v7();
    let dir = made(&store, chat);
    let reading = Pin::of(&dir);

    assert!(claim(&dir).is_none(), "a pinned snapshot is never claimed");
    assert!(dir.exists());

    drop(reading);

    let doomed = claim(&dir).expect("an unpinned snapshot is claimed");

    /* files may still go; no reader lists it */
    assert!(!dir.exists() && doomed.exists());
    assert!(kept_objects(&store, chat).is_empty());
}

#[test]
fn a_removal_cut_short_by_a_crash_is_finished_by_the_next_trim() {
    let root = tempfile::tempdir().unwrap();
    let store = store(root.path());
    let chat = ConversationId::new_v7();
    let dir = made(&store, chat);
    let doomed = claim(&dir).unwrap();

    age(&doomed, GRACE * 2);
    trim_all(&store, GRACE);

    assert!(!doomed.exists());
}

#[tokio::test]
async fn a_snapshot_over_the_live_budget_is_reported_not_kept() {
    let root = tempfile::tempdir().unwrap();
    let store = store(root.path());
    let live = Scratch::create(&store, ConversationId::new_v7()).unwrap();
    let blob = File::create(live.objects().join("blob")).unwrap();

    blob.set_len(LIVE_BUDGET + 1).unwrap();
    assert!(!keep_if_within_budget(live, &store).await);
}
