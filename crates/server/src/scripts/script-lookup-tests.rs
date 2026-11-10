use std::time::Duration;

use markhor_contract::project_env::ProjectEnv;
use tokio::sync::watch;

use super::lookup_env;
use crate::op_error::OpError;
use crate::scripts::process::Ending;

const LONG: Duration = Duration::from_secs(60);

type Found = Result<Result<ProjectEnv, OpError>, Ending>;

fn ending(found: Found) -> Option<Ending> {
    found.err()
}

#[tokio::test]
async fn a_stop_during_the_lookup_ends_it_without_waiting() {
    let (stop, stopped) = watch::channel(false);
    let (_shutdown, closing) = watch::channel(false);
    let lookup = std::future::pending::<Result<ProjectEnv, OpError>>();
    let waiting = tokio::spawn(lookup_env(lookup, stopped, closing, LONG));

    tokio::task::yield_now().await;
    stop.send(true).unwrap();

    let found = tokio::time::timeout(Duration::from_secs(5), waiting).await;

    assert_eq!(ending(found.unwrap().unwrap()), Some(Ending::Stopped));
}

#[tokio::test]
async fn a_stop_already_sent_beats_a_finished_lookup() {
    let (_stop, stopped) = watch::channel(true);
    let (_shutdown, closing) = watch::channel(false);
    let lookup = async { Ok(ProjectEnv::default()) };

    assert_eq!(
        ending(lookup_env(lookup, stopped, closing, LONG).await),
        Some(Ending::Stopped)
    );
}

#[tokio::test(start_paused = true)]
async fn shutdown_or_the_deadline_end_a_lookup_that_never_returns() {
    let (_stop, stopped) = watch::channel(false);
    let (shutdown, closing) = watch::channel(false);
    let lookup = std::future::pending::<Result<ProjectEnv, OpError>>();
    let timed = lookup_env(
        lookup,
        stopped.clone(),
        closing.clone(),
        Duration::from_secs(1),
    );

    assert_eq!(ending(timed.await), Some(Ending::TimedOut));

    shutdown.send(true).unwrap();

    let lookup = std::future::pending::<Result<ProjectEnv, OpError>>();

    assert_eq!(
        ending(lookup_env(lookup, stopped, closing, LONG).await),
        Some(Ending::Stopped)
    );
}
