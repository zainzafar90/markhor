#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::project_search::ProjectSearchResults;

use support::project_search::{found, repo_chat, start};

#[tokio::test]
async fn case_word_and_regex_toggles_change_what_matches() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let (chat, repo) = repo_chat(&client, &server, "site").await;

    std::fs::write(repo.join("t.txt"), "Cat\ncategory\na.c\nabc\n").unwrap();

    let lines = |results: &ProjectSearchResults| -> Vec<u32> {
        results.files[0].hits.iter().map(|hit| hit.line).collect()
    };

    assert_eq!(lines(&found(&client, chat, "q=cat").await), [1, 2]);
    assert_eq!(lines(&found(&client, chat, "q=Cat&case=true").await), [1]);
    assert_eq!(lines(&found(&client, chat, "q=cat&word=true").await), [1]);
    assert_eq!(lines(&found(&client, chat, "q=a.c").await), [3]);
    assert_eq!(
        lines(&found(&client, chat, "q=a.c&regex=true").await),
        [3, 4]
    );
}

#[tokio::test]
async fn long_lines_are_cut_and_a_file_lists_twenty_matches_with_the_rest_counted() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let (chat, repo) = repo_chat(&client, &server, "site").await;
    let many: String = (1..=32).map(|n| format!("needle {n}\n")).collect();

    std::fs::write(repo.join("many.txt"), many).unwrap();
    std::fs::write(
        repo.join("long.txt"),
        format!("{}needle{}\n", "a".repeat(2000), "b".repeat(2000)),
    )
    .unwrap();

    let results = found(&client, chat, "q=needle").await;
    let many = results
        .files
        .iter()
        .find(|file| file.path == "many.txt")
        .unwrap();
    let long = results
        .files
        .iter()
        .find(|file| file.path == "long.txt")
        .unwrap();

    assert_eq!((many.hits.len(), many.more), (20, 12));
    assert!(long.hits[0].text.contains("needle"));
    assert!(long.hits[0].text.chars().count() <= 302);
}

#[tokio::test]
async fn more_than_five_hundred_matches_stop_at_the_cap_and_say_so() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let (chat, repo) = repo_chat(&client, &server, "site").await;

    for file in 0..40 {
        let text: String = (0..30).map(|n| format!("needle {n}\n")).collect();

        std::fs::write(repo.join(format!("f{file:02}.txt")), text).unwrap();
    }

    let results = found(&client, chat, "q=needle").await;
    let listed: usize = results.files.iter().map(|file| file.hits.len()).sum();

    assert!(results.capped);
    assert_eq!(listed, 500);
}

#[tokio::test]
async fn output_past_the_byte_cap_comes_back_partial_without_hanging() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let (chat, repo) = repo_chat(&client, &server, "site").await;
    let line = format!("needle {}\n", "x".repeat(5000));

    for file in 0..4 {
        std::fs::write(repo.join(format!("big{file}.txt")), line.repeat(300)).unwrap();
    }

    let results = found(&client, chat, "q=needle").await;

    assert!(results.partial);
    assert!(!results.files.is_empty());
}
