use markhor_contract::git::{DiffFile, DiffFileStatus, DiffPatch, DiffReply};
use markhor_contract::ids::{ConversationId, EnvironmentId};

use crate::diff::diff_demo::demo_diff;
use crate::diff::diff_lines::{DiffLineKind, MAX_PATCH_LINES, classify};
use crate::diff::diff_view::{DiffFileState, DiffPatchView, diff_view};

fn reply_with(patch: DiffPatch) -> DiffReply {
    let mut reply = demo_diff(EnvironmentId::new_v7(), ConversationId::new_v7());

    reply.files = vec![DiffFile {
        path: "a.bin".to_owned(),
        old_path: Some("b.bin".to_owned()),
        status: DiffFileStatus::Renamed,
        additions: None,
        deletions: None,
        patch,
    }];
    reply
}

#[test]
fn lines_are_coloured_by_kind() {
    let patch =
        "diff --git a/x b/x\n--- a/x\n+++ b/x\n@@ -1 +1 @@\n-old\n+new\n same\n\\ No newline\n";
    let lines = classify(patch).expect("under cap");
    let kinds: Vec<_> = lines.iter().map(|line| line.kind).collect();

    assert_eq!(
        kinds,
        [
            DiffLineKind::Meta,
            DiffLineKind::Meta,
            DiffLineKind::Meta,
            DiffLineKind::Hunk,
            DiffLineKind::Remove,
            DiffLineKind::Add,
            DiffLineKind::Context,
            DiffLineKind::Meta,
        ]
    );
}

#[test]
fn header_dashes_before_a_hunk_are_not_removals() {
    let lines = classify("--- a/x\n+++ b/x\n").expect("under cap");

    assert!(lines.iter().all(|line| line.kind == DiffLineKind::Meta));
}

#[test]
fn a_patch_over_the_line_cap_reads_too_large() {
    let text = format!("@@ -1 +1 @@\n{}", "+x\n".repeat(MAX_PATCH_LINES));
    let view = diff_view(reply_with(DiffPatch::Text { text: text.clone() }));

    assert_eq!(
        view.files[0].patch,
        DiffPatchView::TooLarge {
            bytes: text.len() as u64
        }
    );
}

#[test]
fn a_patch_at_the_cap_still_shows() {
    let text = format!("@@ -1 +1 @@\n{}", "+x\n".repeat(MAX_PATCH_LINES - 1));

    assert!(classify(&text).is_some());
}

#[test]
fn server_patch_states_pass_through() {
    let binary = diff_view(reply_with(DiffPatch::Binary));
    let large = diff_view(reply_with(DiffPatch::TooLarge { bytes: 9 }));

    assert_eq!(binary.files[0].patch, DiffPatchView::Binary);
    assert_eq!(large.files[0].patch, DiffPatchView::TooLarge { bytes: 9 });
    assert_eq!(binary.files[0].state, DiffFileState::Renamed);
    assert_eq!(binary.files[0].additions, None);
}

#[test]
fn the_demo_diff_counts_and_branch_carry_over() {
    let view = diff_view(demo_diff(EnvironmentId::new_v7(), ConversationId::new_v7()));

    assert_eq!(view.base_branch, "main");
    assert_eq!(view.files[0].additions, Some(1));
    assert_eq!(view.files[0].deletions, Some(1));
}
