use markhor_contract::adapter::SessionCut;
use markhor_contract::ids::{NativeSessionId, RunId};

use super::is_unbounded;

fn cut(drops_run: Option<RunId>, keep_until: Option<&str>) -> SessionCut {
    SessionCut {
        drops_run,
        keep_until: keep_until.map(str::to_owned),
        new_session_id: NativeSessionId("new".to_owned()),
        single: false,
    }
}

#[test]
fn a_fork_with_neither_a_dropped_turn_nor_a_tail_is_unbounded() {
    assert!(is_unbounded(Some(&cut(None, None))));
}

#[test]
fn a_tail_pin_or_a_dropped_turn_bounds_the_fork() {
    assert!(!is_unbounded(Some(&cut(None, Some("tail")))));
    assert!(!is_unbounded(Some(&cut(Some(RunId::new_v7()), None))));
}

#[test]
fn no_cut_at_all_is_a_plain_resume_not_an_unbounded_fork() {
    assert!(!is_unbounded(None));
}
