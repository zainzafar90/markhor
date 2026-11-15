use std::time::SystemTime;

use super::*;

fn request(text: &str) -> SearchRequest {
    SearchRequest {
        text: text.to_owned(),
        case_sensitive: false,
        whole_word: false,
        regex: false,
        within: None,
    }
}

async fn done(answer: Result<Answer, OpError>) -> Searched {
    match answer.unwrap() {
        Answer::Done(searched) => searched,
        Answer::Indexing => panic!("still indexing"),
        Answer::Unavailable => panic!("unavailable"),
    }
}

#[tokio::test]
async fn a_search_that_cannot_wait_for_the_build_says_indexing() {
    let dir = crate::files::real_tempdir::real_tempdir();
    let store = IndexStore::default();

    std::fs::write(dir.path().join("a.txt"), "needle\n").unwrap();

    let answer = indexed(&store, dir.path(), &request("needle"), Duration::ZERO).await;

    assert!(matches!(answer, Ok(Answer::Indexing)));
}

#[tokio::test]
async fn once_built_the_same_search_is_answered_from_the_index() {
    let dir = crate::files::real_tempdir::real_tempdir();
    let store = IndexStore::default();

    std::fs::write(dir.path().join("a.txt"), "x\nneedle\n").unwrap();

    let first = indexed(
        &store,
        dir.path(),
        &request("needle"),
        Duration::from_secs(10),
    )
    .await;
    let searched = done(first).await;

    assert_eq!(searched.files[0].path, "a.txt");
    assert_eq!(searched.files[0].hits[0].line, 2);
    assert!(!searched.indexing && !searched.partial && !searched.capped);
}

#[tokio::test]
async fn a_small_folder_sees_a_new_file_on_the_very_next_search() {
    let dir = crate::files::real_tempdir::real_tempdir();
    let store = IndexStore::default();
    let wait = Duration::from_secs(10);

    std::fs::write(dir.path().join("a.txt"), "needle\n").unwrap();
    done(indexed(&store, dir.path(), &request("needle"), wait).await).await;
    std::fs::write(dir.path().join("b.txt"), "needle too\n").unwrap();

    let next = done(indexed(&store, dir.path(), &request("needle"), wait).await).await;

    assert_eq!(next.files.len(), 2);
}

#[tokio::test]
async fn a_big_folder_sees_a_new_file_on_the_very_next_search() {
    let dir = crate::files::real_tempdir::real_tempdir();
    let store = IndexStore::default();
    let wait = Duration::from_secs(60);

    for file in 0..5_001 {
        std::fs::write(dir.path().join(format!("f{file}.txt")), "x\n").unwrap();
    }

    done(indexed(&store, dir.path(), &request("needle"), wait).await).await;
    std::fs::write(dir.path().join("fresh.txt"), "needle\n").unwrap();

    let next = indexed_with(&store, dir.path(), &request("needle"), wait, wait).await;
    let next = done(next).await;

    assert_eq!(next.files.len(), 1);
    assert_eq!(next.files[0].path, "fresh.txt");
}

#[tokio::test]
async fn a_big_folder_sees_a_copy_that_kept_its_old_mtime() {
    let dir = crate::files::real_tempdir::real_tempdir();
    let store = IndexStore::default();
    let wait = Duration::from_secs(60);

    for file in 0..5_001 {
        std::fs::write(dir.path().join(format!("f{file}.txt")), "x\n").unwrap();
    }

    done(indexed(&store, dir.path(), &request("needle"), wait).await).await;

    let copy = std::fs::File::create(dir.path().join("copied.txt")).unwrap();

    std::io::Write::write_all(&mut &copy, b"needle\n").unwrap();
    copy.set_modified(SystemTime::now() - Duration::from_secs(86_400))
        .unwrap();

    let next = indexed_with(&store, dir.path(), &request("needle"), wait, wait).await;
    let next = done(next).await;

    assert_eq!(next.files.len(), 1);
    assert_eq!(next.files[0].path, "copied.txt");
}

#[tokio::test]
async fn matches_past_the_two_mib_git_output_cap_come_back_partial_like_git() {
    let dir = crate::files::real_tempdir::real_tempdir();
    let store = IndexStore::default();
    let line = format!("needle {}\n", "x".repeat(5000));

    for file in 0..4 {
        std::fs::write(dir.path().join(format!("big{file}.txt")), line.repeat(300)).unwrap();
    }

    let wait = Duration::from_secs(10);
    let searched = done(indexed(&store, dir.path(), &request("needle"), wait).await).await;

    assert!(searched.partial);
    assert!(!searched.files.is_empty());
}

#[tokio::test]
async fn a_bad_regex_is_refused_before_any_index_work() {
    let dir = crate::files::real_tempdir::real_tempdir();
    let store = IndexStore::default();
    let mut bad = request("(");

    bad.regex = true;

    let answer = indexed(&store, dir.path(), &bad, Duration::ZERO).await;

    assert!(answer.is_err());
}

#[tokio::test]
async fn warm_starts_a_build_then_reports_ready() {
    let dir = crate::files::real_tempdir::real_tempdir();
    let store = IndexStore::default();

    std::fs::write(dir.path().join("a.txt"), "x\n").unwrap();

    assert_eq!(warm(&store, dir.path()), SearchIndexState::Indexing);

    let Lookup::Building(mut built) = store.lookup(dir.path()) else {
        panic!("the build is running");
    };

    built.wait_for(|done| *done).await.unwrap();

    assert_eq!(warm(&store, dir.path()), SearchIndexState::Ready);
}

#[tokio::test]
async fn a_missing_folder_is_unavailable_and_the_caller_falls_back() {
    let dir = crate::files::real_tempdir::real_tempdir();
    let store = IndexStore::default();
    let gone = dir.path().join("gone");
    let wait = Duration::from_secs(10);

    let first = indexed(&store, &gone, &request("x"), wait).await;
    let again = indexed(&store, &gone, &request("x"), wait).await;

    assert!(matches!(first, Ok(Answer::Unavailable)));
    assert!(matches!(again, Ok(Answer::Unavailable)));
}
