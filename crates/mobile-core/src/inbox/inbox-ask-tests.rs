use markhor_contract::ids::{ApprovalId, BlockId};

use super::*;

fn approval(ordinal: u64, status: ApprovalStatus) -> Block {
    Block {
        block_id: BlockId(format!("b{ordinal}")),
        ordinal,
        command_id: None,
        run_id: None,
        rewound: None,
        kind: BlockKind::Approval {
            approval_id: ApprovalId::new_v7(),
            tool_name: "Bash".to_owned(),
            summary: format!("run {ordinal}"),
            status,
            can_allow_session: false,
            origin: None,
        },
    }
}

fn summary_of(block: Option<&Block>) -> Option<String> {
    match &block?.kind {
        BlockKind::Approval { summary, .. } => Some(summary.clone()),
        _ => None,
    }
}

#[test]
fn the_newest_pending_approval_is_the_ask() {
    let blocks = [
        approval(1, ApprovalStatus::Pending),
        approval(2, ApprovalStatus::Pending),
        approval(3, ApprovalStatus::Allowed),
    ];

    assert_eq!(
        summary_of(pending_approval(&blocks)).as_deref(),
        Some("run 2")
    );
}

#[test]
fn nothing_pending_means_no_ask() {
    assert!(pending_approval(&[approval(1, ApprovalStatus::Allowed)]).is_none());
    assert!(pending_approval(&[]).is_none());
    assert!(pending_question(&[approval(1, ApprovalStatus::Pending)]).is_none());
}

#[test]
fn allow_needs_a_live_connection_and_a_summary_under_the_cap() {
    assert_eq!(allow_rule(24, true), (true, None));
    assert_eq!(allow_rule(4092, true), (true, None));
    assert_eq!(allow_rule(4093, true), (false, Some(AllowBlock::TooLong)));
    assert_eq!(allow_rule(4096, true), (false, Some(AllowBlock::TooLong)));
    assert_eq!(allow_rule(24, false), (false, Some(AllowBlock::NotLive)));
    assert_eq!(allow_rule(4096, false), (false, Some(AllowBlock::TooLong)));
}
