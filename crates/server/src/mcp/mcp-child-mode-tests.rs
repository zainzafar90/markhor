#![allow(clippy::unwrap_used)]

use PermissionMode::{Ask, Auto, AutoAcceptEdits, FullAccess};

use super::*;

fn settings(
    harness: Harness,
    parent: PermissionMode,
    placement: GroupPlacement,
) -> Result<Option<ChatSettings>, OpError> {
    child_settings(harness, parent, None, None, placement)
}

#[test]
fn a_child_of_an_ask_chat_on_an_agent_that_starts_in_full_access_is_lowered_to_ask() {
    let lowered = settings(Harness::Opencode, Ask, GroupPlacement::Worktree).unwrap();

    assert_eq!(lowered.unwrap().permission_mode, Some(Ask));
}

#[test]
fn an_agent_with_no_mode_at_or_below_the_parents_is_refused_not_raised() {
    let refused = settings(Harness::Pi, Ask, GroupPlacement::Worktree);

    assert!(refused.is_err());
    assert!(child_mode(Harness::Pi, AutoAcceptEdits).is_err());
    assert_eq!(child_mode(Harness::Pi, FullAccess).unwrap(), FullAccess);
}

#[test]
fn a_child_never_starts_above_the_parent_even_when_the_agent_could() {
    for parent in PermissionMode::ALL {
        for harness in [Harness::Claude, Harness::Codex, Harness::Opencode] {
            let mode = child_mode(harness, parent).unwrap();

            assert!(mode.rank() <= parent.rank(), "{harness:?} under {parent:?}");
        }
    }
}

#[test]
fn a_parent_in_auto_gets_the_highest_mode_the_agent_has_below_it() {
    assert_eq!(
        child_mode(Harness::Opencode, Auto).unwrap(),
        AutoAcceptEdits
    );
}

#[test]
fn an_agent_that_starts_lower_than_the_parent_keeps_its_own_start() {
    let kept = settings(Harness::Claude, AutoAcceptEdits, GroupPlacement::Worktree).unwrap();

    assert_eq!(kept, None);
    assert_eq!(
        child_mode(Harness::Codex, FullAccess).unwrap(),
        AutoAcceptEdits
    );
}

#[test]
fn the_same_folder_needs_the_parent_and_the_child_both_in_ask() {
    assert!(settings(Harness::Claude, Ask, GroupPlacement::InFolder).is_ok());
    assert!(settings(Harness::Codex, Ask, GroupPlacement::InFolder).is_ok());
    assert!(settings(Harness::Claude, AutoAcceptEdits, GroupPlacement::InFolder).is_err());
    assert!(settings(Harness::Pi, FullAccess, GroupPlacement::InFolder).is_err());
}

#[test]
fn a_message_goes_only_to_a_child_at_or_below_the_parents_current_mode() {
    for parent in PermissionMode::ALL {
        for child in PermissionMode::ALL {
            let sent = check_message(parent, child, false);

            assert_eq!(sent.is_ok(), child.rank() <= parent.rank());
        }
    }
}

#[test]
fn a_message_to_a_child_in_the_same_folder_needs_both_to_ask() {
    assert!(check_message(Ask, Ask, true).is_ok());
    assert!(check_message(AutoAcceptEdits, Ask, true).is_err());
    assert!(check_message(Ask, AutoAcceptEdits, true).is_err());
    assert!(check_message(FullAccess, FullAccess, true).is_err());
}

#[test]
fn a_model_that_looks_like_a_flag_is_refused() {
    let refused = child_settings(
        Harness::Claude,
        Ask,
        Some("--dangerously-skip-permissions"),
        None,
        GroupPlacement::Worktree,
    );

    assert!(refused.is_err());
}
