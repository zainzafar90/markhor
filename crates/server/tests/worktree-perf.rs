#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Instant;

use markhor_adapter_fake::{Barriers, FakeAdapter};

use support::server::TestServer;
use support::workspace::{git, home, make_repo, open_project, worktree_chat, worktrees};

#[tokio::test]
#[ignore = "measures 20 real worktrees with 500 MB each"]
async fn create_and_list_stay_inside_the_budget_on_a_medium_repo() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));

    for folder in 0..50 {
        let sub = repo.join(format!("src/mod{folder}"));

        std::fs::create_dir_all(&sub).unwrap();

        for file in 0..100 {
            std::fs::write(sub.join(format!("f{file}.txt")), vec![b'x'; 100_000]).unwrap();
        }
    }

    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-qm", "five thousand files"]);

    let project = open_project(&client, &repo).await;
    let mut slowest_create = std::time::Duration::ZERO;

    for _ in 0..20 {
        let started = Instant::now();

        worktree_chat(&client, project).await;
        slowest_create = slowest_create.max(started.elapsed());
    }

    let cold = Instant::now();
    let first = worktrees(&client, project).await;
    let cold = cold.elapsed();

    tokio::time::timeout(std::time::Duration::from_secs(60), async {
        loop {
            let list = worktrees(&client, project).await;

            if list["worktrees"]
                .as_array()
                .unwrap()
                .iter()
                .all(|row| row["uncommitted"].is_number() && row["unpushed"].is_number())
            {
                break;
            }

            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap();

    let warm = Instant::now();

    worktrees(&client, project).await;

    let warm = warm.elapsed();

    println!("PERF slowest create {slowest_create:?}, list cold {cold:?}, list warm {warm:?}");
    assert_eq!(first["worktrees"].as_array().unwrap().len(), 20);
    assert!(slowest_create.as_secs_f64() < 2.0, "{slowest_create:?}");
    assert!(cold.as_secs_f64() < 0.4, "{cold:?}");
    assert!(warm.as_secs_f64() < 0.1, "{warm:?}");
}
