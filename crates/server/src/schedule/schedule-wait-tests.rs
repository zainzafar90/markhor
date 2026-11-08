use markhor_contract::command::CommandStatus;
use markhor_contract::schedule_run::ScheduleRunState;

use crate::command::status::set_status;
use crate::schedule::run_row::{WAITING_FOR_YOU, last_run, live_run_view};
use crate::schedule::settle_tests::queued_run;

#[tokio::test]
async fn a_run_stopped_at_an_approval_reads_waiting_for_you_until_it_is_answered() {
    let (_dir, store, task, command) = queued_run(false).await;

    let reasons = store
        .write(move |tx| {
            set_status(tx, command, CommandStatus::Running)?;

            let reason = |tx: &rusqlite::Connection| -> Result<_, crate::op_error::OpError> {
                let run = last_run(tx, task)?.unwrap();

                Ok(live_run_view(tx, &run)?)
            };
            let before = reason(tx)?;

            tx.execute(
                "INSERT INTO approvals (approval_id, conversation_id, command_id, run_id,
                     native_id, tool_name, summary, status, requested_at, can_allow_session)
                 SELECT 'a1', conversation_id, command_id, 'r1', 'n1', 'bash', 'ls', 'pending',
                     '2026-01-01T00:00:00Z', 0
                 FROM schedule_runs WHERE command_id = ?1",
                [command.to_string()],
            )?;

            let waiting = reason(tx)?;

            tx.execute("UPDATE approvals SET status = 'allowed'", [])?;

            Ok((before, waiting, reason(tx)?))
        })
        .await
        .unwrap();

    assert_eq!(reasons.0.state, ScheduleRunState::Running);
    assert_eq!(reasons.0.reason, None);
    assert_eq!(reasons.1.state, ScheduleRunState::Running);
    assert_eq!(reasons.1.reason.as_deref(), Some(WAITING_FOR_YOU));
    assert_eq!(reasons.2.reason, None);
}
