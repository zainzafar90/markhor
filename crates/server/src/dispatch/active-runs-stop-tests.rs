use markhor_contract::ids::RunId;
use tokio::sync::mpsc;

use super::*;

#[test]
fn a_stop_reaches_only_a_run_that_takes_stops() {
    let runs = ActiveRuns::default();
    let (run, other) = (RunId::new_v7(), RunId::new_v7());
    let (stops, mut inbox) = mpsc::channel::<String>(1);

    runs.register(run);
    runs.register(other);
    runs.attach_stops(run, Some(stops));

    assert_eq!(runs.stop_task(run, "t1".into()), Ok(()));
    assert_eq!(inbox.try_recv().as_deref(), Ok("t1"));
    assert_eq!(
        runs.stop_task(other, "t1".into()),
        Err(StopTaskError::Unsupported)
    );
    assert_eq!(
        runs.stop_task(RunId::new_v7(), "t1".into()),
        Err(StopTaskError::NoRun)
    );
}

#[test]
fn a_full_stop_queue_is_refused_not_dropped() {
    let runs = ActiveRuns::default();
    let run = RunId::new_v7();
    let (stops, _inbox) = mpsc::channel::<String>(1);

    runs.register(run);
    runs.attach_stops(run, Some(stops));
    runs.stop_task(run, "a".into()).unwrap();

    assert_eq!(runs.stop_task(run, "b".into()), Err(StopTaskError::Busy));
}

#[test]
fn a_run_takes_stops_only_while_its_channel_is_open() {
    let runs = ActiveRuns::default();
    let run = RunId::new_v7();
    let (stops, inbox) = mpsc::channel::<String>(1);

    assert!(!runs.takes_stops(run));
    runs.register(run);
    assert!(!runs.takes_stops(run));
    runs.attach_stops(run, Some(stops));
    assert!(runs.takes_stops(run));
    drop(inbox);
    assert!(!runs.takes_stops(run));
}
