use std::fs::File;
use std::time::SystemTime;

use zenro_contract::ids::{ConversationId, ProjectId};

use super::*;

fn store(root: &Path) -> ProjectStore {
    ProjectStore::new(root, ProjectId::new_v7())
}

fn age(dir: &Path, by: Duration) {
    File::open(dir)
        .unwrap()
        .set_modified(SystemTime::now() - by)
        .unwrap();
}

#[test]
fn a_scratch_vanishes_unless_kept() {
    let root = tempfile::tempdir().unwrap();
    let store = store(root.path());
    let chat = ConversationId::new_v7();
    let dropped = Scratch::create(&store, chat).unwrap();
    let dropped_objects = dropped.objects();
    let kept = Scratch::create(&store, chat).unwrap().keep();

    drop(dropped);

    assert!(!dropped_objects.exists());
    assert!(kept.join("info/alternates").is_file());
    assert_eq!(kept_objects(&store, chat), [kept]);
}

#[test]
fn old_snapshots_go_but_the_newest_and_young_ones_stay() {
    let root = tempfile::tempdir().unwrap();
    let store = store(root.path());
    let chat = ConversationId::new_v7();
    let made: Vec<PathBuf> = (0..4)
        .map(|_| Scratch::create(&store, chat).unwrap().keep())
        .collect();

    /* generations are named oldest first, so the first two are the oldest */
    for objects in &made[..2] {
        age(objects.parent().unwrap(), GRACE * 2);
    }

    trim(&store.live_dir(chat), NEWEST_KEPT, GRACE);

    assert_eq!(kept_objects(&store, chat).len(), 2);

    for objects in &made[2..] {
        age(objects.parent().unwrap(), GRACE * 2);
    }

    trim_all(&store);

    assert!(!store.live_dir(chat).exists());
}

#[test]
fn no_more_than_the_cap_is_kept_however_young() {
    let root = tempfile::tempdir().unwrap();
    let store = store(root.path());
    let chat = ConversationId::new_v7();

    for _ in 0..MAX_KEPT + 4 {
        Scratch::create(&store, chat).unwrap().keep();
    }

    assert_eq!(kept_objects(&store, chat).len(), MAX_KEPT);
}
