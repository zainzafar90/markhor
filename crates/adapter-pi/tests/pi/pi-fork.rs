use markhor_adapter_pi::PiAdapter;
use markhor_contract::adapter::{Adapter, CutError, CutQuery, TailQuery};
use markhor_contract::ids::{NativeSessionId, RunId};

#[test]
fn pi_cannot_fork_so_rewind_and_fork_stay_off_for_it() {
    let adapter = PiAdapter::from_env();
    let query = CutQuery {
        cwd: "/w".to_owned(),
        native_session_id: NativeSessionId("s".to_owned()),
        drops_run: RunId::new_v7(),
        kept_ref: None,
        dropped_ref: None,
        kept_run: None,
        later_runs: Vec::new(),
        later_refs: Vec::new(),
        config_dir: None,
    };

    assert!(!adapter.capabilities().fork);
    assert_eq!(adapter.resolve_cut(query), Err(CutError::Unsupported));
}

#[test]
fn pi_cannot_pin_a_tail_so_a_latest_turn_fork_fails_closed() {
    let adapter = PiAdapter::from_env();
    let query = TailQuery {
        cwd: "/w".to_owned(),
        native_session_id: NativeSessionId("s".to_owned()),
        run_id: RunId::new_v7(),
        later_runs: Vec::new(),
        kept_ref: None,
        later_refs: Vec::new(),
        config_dir: None,
    };

    assert_eq!(adapter.resolve_tail(query), Err(CutError::Unsupported));
}
