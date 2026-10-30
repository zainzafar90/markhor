#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime};

use markhor_contract::ids::RunId;
use uuid::Uuid;

use support::checkpoint::{Rig, preview, rig, turn, write};
use support::flow::WAIT;
use support::recovery::database;
use support::workspace::git;

fn store_of(dir: &Path) -> PathBuf {
    let root = dir.join("checkpoints");
    let project = std::fs::read_dir(root).unwrap().next().unwrap().unwrap();

    project.path()
}

fn holds(store: &Path, oid: &str) -> bool {
    Command::new("git")
        .arg(format!("--git-dir={}", store.display()))
        .args(["cat-file", "-e", oid])
        .status()
        .unwrap()
        .success()
}

fn age_marker(store: &Path) {
    let marker = File::options()
        .write(true)
        .open(store.join("pruned-at"))
        .unwrap();

    marker
        .set_modified(SystemTime::now() - Duration::from_secs(2 * 24 * 60 * 60))
        .unwrap();
}

async fn marker_is_fresh(store: &Path) {
    let deadline = Instant::now() + WAIT;

    loop {
        let age = std::fs::metadata(store.join("pruned-at"))
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|at| SystemTime::now().duration_since(at).ok());

        if age.is_some_and(|age| age < Duration::from_secs(3_600)) {
            return;
        }

        assert!(Instant::now() < deadline, "the daily prune never ran");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

async fn big_turn(rig: &Rig, content: &str) {
    turn(rig, |repo| write(repo, "big.txt", content)).await;
}

#[tokio::test]
async fn the_daily_prune_reclaims_dropped_turns_and_keeps_every_kept_one_readable() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (old, kept) = ("one ".repeat(50_000), "three ".repeat(50_000));

    big_turn(&rig, &old).await;
    big_turn(&rig, &"two ".repeat(50_000)).await;
    big_turn(&rig, &kept).await;

    let store = store_of(dir.path());
    let oid_of = |text: &str| {
        let file = dir.path().join("probe.txt");

        std::fs::write(&file, text).unwrap();
        git(&rig.repo, &["hash-object", file.to_str().unwrap()])
    };
    let (old_oid, kept_oid) = (oid_of(&old), oid_of(&kept));

    assert!(holds(&store, &old_oid) && holds(&store, &kept_oid));

    let runs: Vec<String> = {
        let conn = database(dir.path());
        let mut statement = conn
            .prepare("SELECT run_id FROM checkpoints WHERE kind = 'start' ORDER BY checkpoint_id")
            .unwrap();

        statement
            .query_map([], |row| row.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };

    database(dir.path())
        .execute(
            "UPDATE checkpoints SET status = 'dropped', tree_id = NULL WHERE run_id IN (?1, ?2)",
            [&runs[0], &runs[1]],
        )
        .unwrap();
    age_marker(&store);
    big_turn(&rig, "four\n").await;
    marker_is_fresh(&store).await;

    assert!(
        !holds(&store, &old_oid),
        "a dropped turn's content is reclaimed"
    );
    assert!(holds(&store, &kept_oid), "a kept turn's content stays");

    let kept_run = RunId(runs[2].parse::<Uuid>().unwrap());
    let dry = preview(&rig, kept_run).await;

    assert_eq!(dry.status, 200, "{}", dry.body);
}

#[tokio::test]
async fn a_pin_ref_left_by_a_crashed_sweep_does_not_protect_dropped_content_forever() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let old = "one ".repeat(50_000);

    big_turn(&rig, &old).await;
    big_turn(&rig, &"two ".repeat(50_000)).await;
    big_turn(&rig, &"three ".repeat(50_000)).await;

    let store = store_of(dir.path());
    let probe = dir.path().join("probe.txt");

    std::fs::write(&probe, &old).unwrap();

    let old_oid = git(&rig.repo, &["hash-object", probe.to_str().unwrap()]);
    let (first_run, first_tree): (String, String) = database(dir.path())
        .query_row(
            "SELECT run_id, tree_id FROM checkpoints WHERE kind = 'end' ORDER BY checkpoint_id LIMIT 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();

    /* the second turn's start holds the first turn's files too */
    database(dir.path())
        .execute(
            "UPDATE checkpoints SET status = 'dropped', tree_id = NULL
             WHERE checkpoint_id <= (SELECT checkpoint_id FROM checkpoints WHERE run_id <> ?1 AND kind = 'end' ORDER BY checkpoint_id LIMIT 1)",
            [&first_run],
        )
        .unwrap();

    /* the sweep that wrote this died before it could delete it */
    let stale = Command::new("git")
        .arg(format!("--git-dir={}", store.display()))
        .args(["update-ref", "refs/keep/57", &first_tree])
        .status()
        .unwrap();

    assert!(stale.success());
    age_marker(&store);
    big_turn(&rig, "three\n").await;
    marker_is_fresh(&store).await;

    assert!(
        !holds(&store, &old_oid),
        "a leftover pin kept a dropped turn alive"
    );
}
