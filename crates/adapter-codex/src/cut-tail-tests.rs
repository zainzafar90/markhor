use std::path::Path;

use markhor_contract::adapter::{CutError, TailQuery};
use markhor_contract::ids::{NativeSessionId, RunId};

use super::{resolve_tail, turn_sent_by_run};

fn turns(marks: &[(&str, bool)]) -> Vec<(String, bool)> {
    marks
        .iter()
        .map(|(id, ours)| ((*id).to_owned(), *ours))
        .collect()
}

fn query(kept_ref: Option<&str>) -> TailQuery {
    TailQuery {
        cwd: "/w".to_owned(),
        native_session_id: NativeSessionId("thread-1".to_owned()),
        run_id: RunId::new_v7(),
        later_runs: Vec::new(),
        kept_ref: kept_ref.map(str::to_owned),
        later_refs: Vec::new(),
        config_dir: None,
    }
}

#[test]
fn the_tail_is_the_turn_the_run_sent_not_a_newer_one() {
    let listed = turns(&[("t4", false), ("t3", false), ("t2", true), ("t1", false)]);

    assert_eq!(turn_sent_by_run(&listed), Some("t2"));
}

#[test]
fn a_run_no_turn_carries_has_no_tail() {
    assert_eq!(
        turn_sent_by_run(&turns(&[("t2", false), ("t1", false)])),
        None
    );
}

#[test]
fn the_stored_turn_id_is_the_tail_and_codex_is_not_asked() {
    let tail = resolve_tail(Path::new("/nonexistent/codex"), &query(Some("turn-7")));

    assert_eq!(tail, Ok("turn-7".to_owned()));
}

#[test]
fn without_a_stored_id_a_codex_that_cannot_start_is_an_error_not_a_guess() {
    let tail = resolve_tail(Path::new("/nonexistent/codex"), &query(None));

    assert!(matches!(
        tail,
        Err(CutError::Unreadable(_) | CutError::NotFound(_))
    ));
}
