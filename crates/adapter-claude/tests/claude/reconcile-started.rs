use markhor_contract::reconcile::Reconciled;

use crate::reconcile::{reconcile_as, request};

#[tokio::test]
async fn missing_history_after_the_agent_reported_the_session_stays_unknown() {
    let started = reconcile_as(None, |session| {
        let mut asked = request(session, false);

        asked.started = true;

        asked
    })
    .await;
    let never = reconcile_as(None, |session| request(session, false)).await;

    assert!(matches!(started, Reconciled::Unknown { .. }), "{started:?}");
    assert!(matches!(never, Reconciled::NotStarted { .. }), "{never:?}");
}
