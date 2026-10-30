use markhor_contract::reconcile::Reconciled;

use crate::history::{Entry, EntryKind};
use crate::verdict::judge;

/* dispatch time; slack reaches back 5 s */
const DISPATCH: i64 = 100_000;

fn user(text: &str, at: i64) -> Entry {
    Entry {
        at: Some(at),
        kind: EntryKind::User { text: text.into() },
    }
}

fn reply(stop: &str, calls: &[&str]) -> Entry {
    Entry {
        at: Some(DISPATCH + 20),
        kind: EntryKind::Assistant {
            text: "done".into(),
            tool_calls: calls.iter().map(|call| (*call).to_owned()).collect(),
            stop_reason: stop.into(),
        },
    }
}

fn result(call: &str) -> Entry {
    Entry {
        at: Some(DISPATCH + 21),
        kind: EntryKind::ToolResult {
            call_id: call.into(),
        },
    }
}

fn verdict(entries: &[Entry]) -> Reconciled {
    judge(entries, "go", DISPATCH, "")
}

#[test]
fn a_finished_turn_after_the_prompt_completes() {
    let entries = [
        user("go", DISPATCH + 10),
        reply("toolUse", &["c"]),
        result("c"),
        reply("stop", &[]),
    ];

    assert!(matches!(
        verdict(&entries),
        Reconciled::Completed { text: Some(text), .. } if text == "donedone"
    ));
}

#[test]
fn unfinished_missing_and_repeated_prompts_are_not_completed() {
    let open_tool = [user("go", DISPATCH + 10), reply("toolUse", &["c"])];
    let errored = [user("go", DISPATCH + 10), reply("error", &[])];
    let silent = [user("go", DISPATCH + 10)];
    let twice = [user("go", DISPATCH + 10), user("go", DISPATCH + 11)];
    let long_ago = [user("go", DISPATCH - 60_000)];

    assert!(matches!(
        verdict(&open_tool),
        Reconciled::Interrupted { .. }
    ));
    assert!(matches!(verdict(&errored), Reconciled::Interrupted { .. }));
    assert!(matches!(verdict(&silent), Reconciled::Interrupted { .. }));
    assert!(matches!(verdict(&twice), Reconciled::Unknown { .. }));
    assert!(matches!(verdict(&long_ago), Reconciled::NotStarted { .. }));
}

#[test]
fn a_reference_prefix_matches_and_any_other_new_prompt_is_unknown() {
    let prefixed = [
        user("Reference (read-only): /r — hint\n\ngo", DISPATCH + 10),
        reply("stop", &[]),
    ];
    let other = [user("go on", DISPATCH + 10), reply("stop", &[])];
    let other_long_ago = [user("go on", DISPATCH - 60_000), reply("stop", &[])];

    assert!(matches!(verdict(&prefixed), Reconciled::Completed { .. }));
    assert!(matches!(verdict(&other), Reconciled::Unknown { .. }));
    assert!(matches!(
        verdict(&other_long_ago),
        Reconciled::NotStarted { .. }
    ));
}

#[test]
fn an_earlier_turn_inside_the_slack_never_answers_for_this_one() {
    let rewritten_after = [
        user("go", DISPATCH - 1_000),
        reply("stop", &[]),
        user("continue go", DISPATCH + 10),
    ];
    let unsaved = [user("go", DISPATCH - 1_000), reply("stop", &[])];

    assert!(matches!(
        verdict(&rewritten_after),
        Reconciled::Unknown { .. }
    ));
    assert!(matches!(verdict(&unsaved), Reconciled::Unknown { .. }));
}

#[test]
fn a_newer_unmatched_prompt_after_the_match_is_unknown() {
    let followed = [
        user("go", DISPATCH + 10),
        reply("stop", &[]),
        user("go on", DISPATCH + 30),
    ];
    let older_turn_first = [
        user("hello", DISPATCH - 2_000),
        reply("stop", &[]),
        user("go", DISPATCH + 10),
        reply("stop", &[]),
    ];

    assert!(matches!(verdict(&followed), Reconciled::Unknown { .. }));
    assert!(matches!(
        verdict(&older_turn_first),
        Reconciled::Completed { .. }
    ));
}
