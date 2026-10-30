#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::reply::{ErrorCode, ErrorReply};
use markhor_contract::terminal::TerminalInputReply;
use serde_json::json;

use support::terminal::{Shell, Watch, chat};
use support::terminal_world::{server, terminal_client};

#[tokio::test]
async fn a_viewer_resumes_from_its_offset_and_a_late_one_gets_a_snapshot() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = terminal_client(&server);
    let (chat_id, _) = chat(&client, &server, "site").await;
    let mut shell = Shell::start(&client, chat_id).await;
    let mut first = Watch::open(&client, shell.id, None).await;

    shell.type_text(&client, "echo one-$((1+1))\n").await;
    first.until("one-2\r\n").await;

    let resume: u64 = first.last_id.clone().unwrap().parse().unwrap();

    shell.type_text(&client, "echo two-$((1+2))\n").await;
    first.until("two-3\r\n").await;

    let mut resumed = Watch::open(&client, shell.id, Some(resume)).await;
    let mut late = Watch::open(&client, shell.id, None).await;
    let new_only = resumed.until("two-3\r\n").await;
    let everything = late.until("two-3\r\n").await;

    assert!(!new_only.contains("one-2\r\n"), "{new_only}");
    assert!(everything.contains("one-2\r\n"), "{everything}");
    assert_eq!(late.events[0], "snapshot");
}

#[tokio::test]
async fn a_viewer_behind_the_kept_output_gets_a_snapshot_marked_dropped() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = terminal_client(&server);
    let (chat_id, _) = chat(&client, &server, "site").await;
    let mut shell = Shell::start(&client, chat_id).await;
    let mut first = Watch::open(&client, shell.id, None).await;

    shell
        .type_text(
            &client,
            "head -c 3000000 /dev/zero | tr '\\0' x; echo done-$((2*21))\n",
        )
        .await;
    first.until("done-42\r\n").await;

    let mut behind = Watch::open(&client, shell.id, Some(10)).await;
    let frame = behind.until_event("snapshot").await;
    let value: serde_json::Value = serde_json::from_str(&frame.data).unwrap();

    assert_eq!(value["dropped"], true);
}

#[tokio::test]
async fn a_retried_input_batch_types_once() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = terminal_client(&server);
    let (chat_id, _) = chat(&client, &server, "site").await;
    let shell = Shell::start(&client, chat_id).await;
    let mut watch = Watch::open(&client, shell.id, None).await;
    let line = b"echo mark-$((3+4))\n";
    let first = shell.send_raw(&client, 0, line).await;
    let retry = shell.send_raw(&client, 0, line).await;

    watch.until("mark-7\r\n").await;

    assert!(first.json::<TerminalInputReply>().applied);
    assert!(!retry.json::<TerminalInputReply>().applied);
    assert_eq!(
        watch.seen.matches("mark-7\r\n").count(),
        1,
        "{}",
        watch.seen
    );
}

#[tokio::test]
async fn input_over_64_kib_or_not_base64_is_refused_and_the_shell_still_works() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = terminal_client(&server);
    let (chat_id, _) = chat(&client, &server, "site").await;
    let mut shell = Shell::start(&client, chat_id).await;
    let big = shell.send_raw(&client, 0, &vec![b'a'; 64 * 1024 + 1]).await;
    let path = format!("/v1/terminals/{}/input", shell.id);
    let body = json!({ "client_id": shell.client_id, "seq": 0, "data": "***" });
    let garbled = client.post(&path, &body).await;
    let mut watch = Watch::open(&client, shell.id, None).await;

    shell.type_text(&client, "echo ok-$((5+5))\n").await;
    watch.until("ok-10\r\n").await;

    assert_eq!(big.status, 400, "{}", big.body);
    assert_eq!(garbled.status, 400, "{}", garbled.body);
}

#[tokio::test]
async fn a_resize_reaches_the_shell() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = terminal_client(&server);
    let (chat_id, _) = chat(&client, &server, "site").await;
    let mut shell = Shell::start(&client, chat_id).await;
    let mut watch = Watch::open(&client, shell.id, None).await;
    let path = format!("/v1/terminals/{}/resize", shell.id);

    assert_eq!(
        client
            .post(&path, &json!({ "cols": 100, "rows": 30 }))
            .await
            .status,
        200
    );
    assert_eq!(
        client
            .post(&path, &json!({ "cols": 0, "rows": 30 }))
            .await
            .status,
        400
    );

    shell.type_text(&client, "stty size\n").await;
    watch.until("30 100\r\n").await;
}

#[tokio::test]
async fn input_has_its_own_limit_and_is_not_held_to_120_posts_a_minute() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = terminal_client(&server);
    let (chat_id, _) = chat(&client, &server, "site").await;
    let mut shell = Shell::start(&client, chat_id).await;
    let mut limited = None;

    for _ in 0..1500 {
        let reply = shell.type_text(&client, "x").await;

        if reply.status == 429 {
            limited = Some(reply);
            break;
        }

        assert_eq!(reply.status, 200, "{}", reply.body);
    }

    let limited = limited.expect("a flood of writes is limited");

    assert!(
        shell.seq > 120,
        "the shared 120 a minute limit must not apply: {}",
        shell.seq
    );
    assert!(limited.header("retry-after").is_some());
    assert_eq!(limited.json::<ErrorReply>().error, ErrorCode::RateLimited);
}
