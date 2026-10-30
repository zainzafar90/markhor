use crate::import::status::{Activity, terminal_active};

const NOW: u64 = 10_000_000;

fn activity(file_ago: Option<u64>, markhor_ago: Option<u64>, run_active: bool) -> Activity {
    Activity {
        file_ms: file_ago.map(|ago| NOW - ago),
        markhor_ms: markhor_ago.map(|ago| NOW - ago),
        run_active,
        now_ms: NOW,
    }
}

#[test]
fn a_fresh_write_after_markhors_last_event_looks_like_a_terminal() {
    assert!(terminal_active(&activity(Some(1_000), Some(60_000), false)));
}

#[test]
fn markhors_own_run_writes_are_not_a_terminal() {
    assert!(!terminal_active(&activity(Some(1_000), Some(3_000), false)));
    assert!(!terminal_active(&activity(Some(1_000), Some(60_000), true)));
}

#[test]
fn an_old_write_or_a_missing_file_is_not_active() {
    assert!(!terminal_active(&activity(
        Some(600_000),
        Some(900_000),
        false
    )));
    assert!(!terminal_active(&activity(None, None, false)));
}
