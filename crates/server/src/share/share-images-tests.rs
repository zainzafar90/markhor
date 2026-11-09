use markhor_contract::attachment::{AttachmentKind, AttachmentRef};
use markhor_contract::block::{Block, BlockKind};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::AttachmentId;

use super::*;
use crate::share::item_fixtures::{block, reply};

const MIB: u64 = 1024 * 1024;

fn file(kind: AttachmentKind, size: u64) -> AttachmentRef {
    AttachmentRef {
        attachment_id: AttachmentId::new_v7(),
        name: "a".to_owned(),
        mime: "image/png".to_owned(),
        kind,
        size,
        width: None,
        height: None,
        thumbnail: false,
        as_file: false,
    }
}

fn user(ordinal: u64, attachments: Vec<AttachmentRef>) -> Block {
    block(
        ordinal,
        BlockKind::UserText {
            text: "look".to_owned(),
            status: CommandStatus::Completed,
            recovery: None,
            attachments,
            sent_at: None,
            bookmarked: false,
        },
    )
}

#[test]
fn images_are_counted_across_turns_and_files_are_skipped() {
    let first = file(AttachmentKind::Image, MIB);
    let note = file(AttachmentKind::File, MIB);
    let second = file(AttachmentKind::Image, MIB);
    let blocks = [
        user(1, vec![note, first.clone()]),
        reply(2, "ok"),
        user(3, vec![second.clone()]),
    ];

    assert_eq!(pick_image(&blocks, None, None, 0), Pick::Found(first));
    assert_eq!(pick_image(&blocks, None, None, 1), Pick::Found(second));
    assert_eq!(pick_image(&blocks, None, None, 2), Pick::Missing);
}

#[test]
fn the_range_decides_which_turns_count() {
    let late = file(AttachmentKind::Image, MIB);
    let blocks = [
        user(1, vec![file(AttachmentKind::Image, MIB)]),
        user(3, vec![late.clone()]),
    ];

    assert_eq!(pick_image(&blocks, Some(3), None, 0), Pick::Found(late));
}

#[test]
fn an_image_past_five_mib_in_total_is_over_budget_and_a_small_one_after_it_fits() {
    let blocks = [user(
        1,
        vec![
            file(AttachmentKind::Image, 3 * MIB),
            file(AttachmentKind::Image, 3 * MIB),
            file(AttachmentKind::Image, MIB),
        ],
    )];

    assert!(matches!(pick_image(&blocks, None, None, 0), Pick::Found(_)));
    assert_eq!(pick_image(&blocks, None, None, 1), Pick::OverBudget);
    assert!(matches!(pick_image(&blocks, None, None, 2), Pick::Found(_)));
}
