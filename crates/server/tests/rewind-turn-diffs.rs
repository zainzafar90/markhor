#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::ids::CommandId;

use support::checkpoint::{rig, two_turns};
use support::flow::page;
use support::rewind::{rewind, shown, undo};
use support::turn_diff::{turn_diff, turns};

#[tokio::test]
async fn hidden_turns_leave_the_diff_list_and_explicit_endpoints_until_undo() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, second) = two_turns(&rig).await;
    let target = page(&rig.client, rig.chat)
        .await
        .blocks
        .into_iter()
        .filter(|block| {
            block.command_id.is_some()
                && matches!(
                    block.kind,
                    markhor_contract::block::BlockKind::UserText { .. }
                )
        })
        .max_by_key(|block| block.ordinal)
        .unwrap()
        .block_id
        .0;
    let expected = shown(&rig.client, rig.chat).await;
    let id = CommandId::new_v7();

    assert_eq!(
        rewind(&rig.client, rig.chat, id, &target, expected, None)
            .await
            .status,
        200
    );

    let visible = turns(&rig).await;

    assert_eq!(visible.len(), 1);
    assert_eq!(visible[0]["run_id"], first.to_string());
    assert_eq!(turn_diff(&rig, second, "end").await.status, 404);
    assert_eq!(
        turn_diff(&rig, first, &second.to_string()).await.status,
        404
    );
    assert_eq!(
        undo(&rig.client, rig.chat, &id.to_string()).await.status,
        200
    );
    assert_eq!(turns(&rig).await.len(), 2);
    assert_eq!(turn_diff(&rig, second, "end").await.status, 200);
}
