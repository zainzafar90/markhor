use std::sync::atomic::AtomicUsize;
use std::time::{Duration, Instant};

use markhor_contract::ids::ConversationId;

use super::*;

fn warm(group: u32) -> Owned {
    let process = WarmProcess {
        conversation_id: ConversationId::new_v7(),
        process_group: group,
        start_marker: format!("marker {group}"),
    };

    Owned {
        owner: format!("warm {group}"),
        identity: (group, process.start_marker.clone()),
        warm: Some(process),
    }
}

fn run(group: u32) -> Owned {
    Owned {
        owner: format!("run {group}"),
        identity: (group, format!("marker {group}")),
        warm: None,
    }
}

#[test]
fn a_failed_cleanup_keeps_its_warm_row_and_a_confirmed_one_is_forgotten() {
    let owned = [warm(10), warm(11)];
    let outcomes = stop_each_once(&owned, 2, |(group, _)| match group {
        10 => Err("EPERM".to_owned()),
        _ => Ok(Leftover::Killed),
    });
    let (stopped, confirmed, _) = settle(&owned, &outcomes);

    assert_eq!(stopped, 1);
    assert_eq!(confirmed, vec![owned[1].warm.clone().unwrap()]);
}

#[test]
fn a_process_owned_by_a_run_and_a_warm_row_is_stopped_once() {
    let owned = [run(20), warm(20)];
    let calls = AtomicUsize::new(0);
    let outcomes = stop_each_once(&owned, 4, |_| {
        calls.fetch_add(1, Ordering::SeqCst);

        Ok(Leftover::Terminated)
    });
    let (stopped, confirmed, _) = settle(&owned, &outcomes);

    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!((stopped, confirmed.len()), (1, 1));
}

#[test]
fn slow_cleanups_run_side_by_side_but_never_more_than_the_bound() {
    let owned: Vec<Owned> = (30..38).map(warm).collect();
    let (running, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let started = Instant::now();

    stop_each_once(&owned, 4, |_| {
        let now = running.fetch_add(1, Ordering::SeqCst) + 1;

        most.fetch_max(now, Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(150));
        running.fetch_sub(1, Ordering::SeqCst);

        Ok(Leftover::Killed)
    });

    assert!(started.elapsed() < Duration::from_millis(8 * 150));
    assert_eq!(most.load(Ordering::SeqCst), 4);
}

#[test]
fn script_cleanup_errors_and_orphaned_groups_keep_their_ownership_records() {
    let owned = [run(50), run(51), run(52)];
    let outcomes = stop_each_once(&owned, 2, |(group, _)| match group {
        50 => Ok(Leftover::Orphaned),
        51 => Err("cleanup denied".to_owned()),
        _ => Ok(Leftover::Reused),
    });
    let (_, _, cleared) = settle(&owned, &outcomes);

    assert_eq!(cleared, [owned[2].identity.clone()]);
}
