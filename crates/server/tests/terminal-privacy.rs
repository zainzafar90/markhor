#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use support::recovery::database;
use support::terminal::{Shell, Watch, chat};
use support::terminal_world::{files_under, gone, server, start_job, terminal_client};

#[tokio::test]
async fn no_terminal_bytes_reach_the_data_dir_the_database_or_the_journal() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = terminal_client(&server);
    let (chat_id, _) = chat(&client, &server, "site").await;
    let mut shell = Shell::start(&client, chat_id).await;
    let mut watch = Watch::open(&client, shell.id, None).await;

    shell
        .type_text(&client, "echo zz$((40+2))secret; cat\n")
        .await;
    shell.type_text(&client, "qq55typed\n").await;
    watch.until("zz42secret").await;
    watch.until("qq55typed").await;
    shell.close(&client).await;

    let data_dir = server.data_dir.clone();

    server.stop();

    let mut files = Vec::new();

    files_under(&data_dir, &mut files);

    for needle in [&b"zz42secret"[..], &b"qq55typed"[..]] {
        let leaked = files
            .iter()
            .any(|bytes| bytes.windows(needle.len()).any(|window| window == needle));

        assert!(
            !leaked,
            "{} reached the data dir",
            String::from_utf8_lossy(needle)
        );
    }
}

fn recorded_groups(data_dir: &std::path::Path) -> i64 {
    database(data_dir)
        .query_row(
            "SELECT COUNT(*) FROM owned_processes WHERE kind = 'terminal'",
            [],
            |row| row.get(0),
        )
        .unwrap()
}

async fn recorded_count_is(data_dir: &std::path::Path, count: i64) -> bool {
    for _ in 0..100 {
        if recorded_groups(data_dir) == count {
            return true;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    false
}

#[tokio::test]
async fn a_shell_group_is_recorded_for_the_boot_sweep_and_forgotten_when_it_ends() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = terminal_client(&server);
    let (chat_id, _) = chat(&client, &server, "site").await;
    let shell = Shell::start(&client, chat_id).await;

    assert!(recorded_count_is(&server.data_dir, 1).await);

    shell.close(&client).await;

    assert!(recorded_count_is(&server.data_dir, 0).await);
}

#[tokio::test]
async fn a_crashed_server_leaves_no_shell_or_background_job_running() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = terminal_client(&server);
    let (chat_id, _) = chat(&client, &server, "site").await;
    let mut shell = Shell::start(&client, chat_id).await;
    let mut watch = Watch::open(&client, shell.id, None).await;
    let job = start_job(&client, &mut shell, &mut watch).await;

    server.crash();

    assert!(gone(job).await, "a job outlived a crashed server");
}
