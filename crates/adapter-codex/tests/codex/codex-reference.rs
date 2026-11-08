use markhor_contract::adapter::{AdapterEvent, TurnEndStatus, TurnRequest};
use markhor_contract::project::ReferenceDir;
use serde_json::json;

use crate::fake_codex::{FakeCodex, collect, ended, fake, fast_timeouts};

fn with_references(fake: &FakeCodex, names: &[&str]) -> TurnRequest {
    let mut request = fake.request(false, None);

    for name in names {
        let dir = fake.cwd.join("..").join(name);

        std::fs::create_dir_all(&dir).unwrap();

        request.references.push(ReferenceDir {
            path: dir.display().to_string(),
            hint: None,
        });
    }

    request
}

#[tokio::test]
async fn references_never_reach_the_sandbox_or_writable_roots() {
    for names in [&[][..], &["refs"], &["refs", "docs"]] {
        let fake = fake("turn", "text-turn.jsonl");
        let request = with_references(&fake, names);
        let cwd = request.cwd.clone();

        let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

        collect(&mut handle).await;

        let sent = fake.sent();
        let turn = sent[3]["params"].as_object().unwrap();
        let mut keys: Vec<&str> = turn.keys().map(String::as_str).collect();

        keys.sort_unstable();

        assert_eq!(
            fake.logged("args").trim(),
            "app-server\n-c\nnotify=[]",
            "{names:?}"
        );
        assert_eq!(sent[2]["params"], json!({ "cwd": cwd }), "{names:?}");

        assert_eq!(
            keys,
            [
                "approvalPolicy",
                "approvalsReviewer",
                "clientUserMessageId",
                "cwd",
                "input",
                "sandboxPolicy",
                "summary",
                "threadId"
            ],
            "{names:?}"
        );

        assert_eq!(
            turn["sandboxPolicy"],
            json!({ "type": "readOnly" }),
            "{names:?}"
        );
    }
}

#[tokio::test]
async fn a_file_change_into_a_reference_is_declined_without_asking() {
    let fake = fake("turn", "file-approval-reference.jsonl");
    let request = with_references(&fake, &["refs"]);
    let root = fake.cwd.join("../refs").canonicalize().unwrap();

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;

    let message = format!(
        "Denied in Markhor: ../refs/b.rs is inside the read-only reference folder {}",
        root.display()
    );

    assert!(
        !events
            .iter()
            .any(|event| matches!(event, AdapterEvent::ApprovalRequested { .. })),
        "{events:?}"
    );

    assert!(
        events.contains(&AdapterEvent::ToolResult {
            tool_id: "call-2".into(),
            is_error: true,
            output: message,
        }),
        "{events:?}"
    );

    assert!(
        fake.sent()
            .contains(&json!({ "id": 101, "result": { "decision": "decline" } }))
    );

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}

#[tokio::test]
async fn the_same_file_change_without_references_still_asks() {
    let fake = fake("turn", "file-approval-reference.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    loop {
        match crate::fake_codex::next_event(&mut handle).await {
            Some(AdapterEvent::ApprovalRequested { native_id, .. }) => {
                assert_eq!(native_id, "101");

                return;
            }
            Some(_) => continue,
            None => panic!("turn ended before asking"),
        }
    }
}
