use zenro_adapter_pi::PiAdapter;
use zenro_contract::adapter::{Adapter, CutError, CutQuery};
use zenro_contract::ids::{NativeSessionId, RunId};

#[test]
fn pi_cannot_fork_so_rewind_and_fork_stay_off_for_it() {
    let adapter = PiAdapter::from_env();
    let query = CutQuery {
        cwd: "/w".to_owned(),
        native_session_id: NativeSessionId("s".to_owned()),
        drops_run: RunId::new_v7(),
        kept_ref: None,
        config_dir: None,
    };

    assert!(!adapter.capabilities().fork);
    assert_eq!(adapter.resolve_cut(query), Err(CutError::Unsupported));
}
