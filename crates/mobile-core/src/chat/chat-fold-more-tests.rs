use markhor_contract::block::BlockKind;
use serde_json::json;

use super::tests::{CMD, RUN, accepted, apply, envelope};
use super::*;

#[test]
fn deltas_append_and_tool_results_merge_into_their_call() {
    let mut index = BlockIndex::default();

    apply(
        &mut index,
        &envelope(
            1,
            None,
            "run.text",
            json!({"block_id": "txt:a", "text": "Hel"}),
        ),
    );

    apply(
        &mut index,
        &envelope(
            2,
            None,
            "run.text",
            json!({"block_id": "txt:a", "text": "lo"}),
        ),
    );

    apply(
        &mut index,
        &envelope(
            3,
            None,
            "run.tool_call",
            json!({"tool_id": "t1", "name": "Bash", "input_preview": "ls", "input_blob_id": null}),
        ),
    );

    apply(
        &mut index,
        &envelope(
            4,
            None,
            "run.tool_result",
            json!({"tool_id": "t1", "is_error": true, "output_preview": "boom", "blob_id": null}),
        ),
    );

    let BlockKind::AssistantText { text } = &index.get("txt:a").unwrap().kind else {
        panic!("text");
    };

    let BlockKind::Tool {
        name,
        is_error,
        output_preview,
        ..
    } = &index.get(&format!("tool:{RUN}:t1")).unwrap().kind
    else {
        panic!("tool");
    };

    assert_eq!(text, "Hello");

    assert_eq!(
        (name.as_str(), *is_error, output_preview.as_deref()),
        ("Bash", Some(true), Some("boom"))
    );

    assert_eq!(index.len(), 2);
}

#[test]
fn a_run_end_sets_the_status_and_adds_one_run_block() {
    let mut index = BlockIndex::default();

    let end = envelope(
        2,
        Some(CMD),
        "run.ended",
        json!({"status": "failed", "error": "bad"}),
    );

    apply(&mut index, &accepted(1, CMD, "queue_next", "x"));
    apply(&mut index, &end);
    assert!(apply(&mut index, &end).is_empty());

    assert!(matches!(
        index.get(&format!("run:{RUN}")).unwrap().kind,
        BlockKind::RunStatus { .. }
    ));
}

#[test]
fn an_approval_request_adds_a_pending_block_its_resolution_updates() {
    let mut index = BlockIndex::default();
    let id = "01920000-0000-7000-8000-0000000000d1";

    apply(
        &mut index,
        &envelope(
            1,
            None,
            "run.approval_requested",
            json!({"approval_id": id, "tool_name": "Bash", "summary": "ls"}),
        ),
    );

    assert!(
        apply(
            &mut index,
            &envelope(
                2,
                None,
                "run.approval_resolved",
                json!({"approval_id": id, "status": "allowed"})
            )
        )
        .len()
            == 1
    );

    assert!(
        apply(
            &mut index,
            &envelope(
                3,
                None,
                "run.approval_resolved",
                json!({"approval_id": id, "status": "allowed"})
            )
        )
        .is_empty()
    );
}
