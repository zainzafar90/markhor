use std::time::Duration;

use markhor_contract::ids::ProjectId;
use markhor_contract::turn_diff::TurnFile;

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::name_bytes::to_hex;
use crate::checkpoint::store::ProjectStore;
use crate::checkpoint::summary::summarize;
use crate::checkpoint::turn_files::turn_files;
use crate::checkpoint::turn_patch::PatchAsk;

const BAD: &[u8] = b"bad-\xff.txt";
const ALSO_BAD: &[u8] = b"bad-\xfe.txt";

struct Bare {
    _dir: tempfile::TempDir,
    env: GitEnv,
    deadline: Deadline,
}

fn bare() -> Bare {
    let dir = tempfile::tempdir().unwrap();
    let store = ProjectStore::new(dir.path(), ProjectId::new_v7());

    std::fs::create_dir_all(dir.path().join("objects")).unwrap();
    store
        .prepare(&dir.path().join("objects"), &dir.path().join("absent"))
        .unwrap();

    Bare {
        env: GitEnv::bare(store.dir()),
        _dir: dir,
        deadline: Deadline::after(Duration::from_secs(5)),
    }
}

async fn text_of(rig: &Bare, args: &[&str], input: Vec<u8>) -> String {
    let out = rig.env.ok(args, Some(input), rig.deadline).await.unwrap();

    String::from_utf8(out).unwrap().trim().to_owned()
}

/* tree with raw-byte file names */
async fn tree_of(rig: &Bare, files: &[(&[u8], &str)]) -> String {
    let mut records = Vec::new();

    for (name, content) in files {
        let oid = text_of(
            rig,
            &["hash-object", "-w", "--stdin"],
            content.as_bytes().to_vec(),
        )
        .await;

        records.extend_from_slice(format!("100644 blob {oid}\t").as_bytes());
        records.extend_from_slice(name);
        records.push(0);
    }

    text_of(rig, &["mktree", "-z"], records).await
}

#[tokio::test]
async fn names_that_look_the_same_once_shown_cannot_become_one_summary_path() {
    let rig = bare();
    let empty = tree_of(&rig, &[]).await;
    let tree = tree_of(&rig, &[(BAD, "a"), (ALSO_BAD, "b")]).await;
    let result = summarize(&rig.env, &empty, &tree, rig.deadline).await;

    assert!(
        result.is_err(),
        "a replacement character would name another file"
    );
}

#[tokio::test]
async fn a_name_that_is_not_utf_8_round_trips_as_bytes_through_the_file_list() {
    let rig = bare();
    let empty = tree_of(&rig, &[]).await;
    let tree = tree_of(&rig, &[(BAD, "agent"), (b"plain.txt", "x")]).await;
    let summary = summarize(&rig.env, &empty, &tree, rig.deadline)
        .await
        .unwrap();
    let files = turn_files(&rig.env, &empty, &tree, &summary, rig.deadline)
        .await
        .unwrap();
    let find = |shown: &str| -> &TurnFile { files.iter().find(|f| f.path == shown).unwrap() };

    assert_eq!(find("bad-\u{fffd}.txt").path_hex, Some(to_hex(BAD)));
    assert_eq!(find("plain.txt").path_hex, None);
}

#[tokio::test]
async fn the_patch_of_a_non_utf_8_name_reads_by_its_exact_bytes() {
    let rig = bare();
    let empty = tree_of(&rig, &[]).await;
    let tree = tree_of(&rig, &[(BAD, "agent\n")]).await;
    let ask = PatchAsk {
        tree: None,
        path: "bad-\u{fffd}.txt".to_owned(),
        old_path: None,
        path_hex: Some(to_hex(BAD)),
        old_path_hex: None,
    };
    let section = crate::checkpoint::turn_patch::file_section(&rig.env, &empty, &tree, &ask)
        .await
        .unwrap()
        .expect("the file is in the diff");

    assert!(section.text.unwrap().contains("+agent"));
}

#[tokio::test]
async fn a_saved_non_utf_8_name_is_read_back_by_its_exact_bytes() {
    let rig = bare();
    let tree = tree_of(&rig, &[(BAD, "agent"), (ALSO_BAD, "other")]).await;
    let shown = "bad-\u{fffd}.txt".to_owned();
    let mut names = crate::checkpoint::restore_names::Names::default();

    names.note(&shown, Some(BAD.to_vec())).unwrap();

    let paths = [shown.clone()];
    let found =
        crate::checkpoint::restore_tree::entries(&rig.env, &tree, (&paths, &names), rig.deadline)
            .await
            .unwrap();
    let oid = text_of(&rig, &["hash-object", "--stdin"], b"agent".to_vec()).await;

    assert_eq!(found.len(), 1, "the other name must not match");
    assert_eq!(found[&shown].oid, oid);
}

#[test]
fn a_shown_non_utf8_name_is_not_restorable() {
    assert!(!crate::checkpoint::name_bytes::restorable(
        "bad-\u{fffd}.txt"
    ));
    assert!(crate::checkpoint::name_bytes::restorable("src/a.rs"));
}
