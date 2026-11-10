use super::*;
use crate::schedule::test_rig::{NOW, body, rig};

#[tokio::test]
async fn an_unconfirmed_send_survives_restart_as_the_same_pending_send() {
    let (_dir, store, adapters, chat) = rig().await;
    let request = body(chat, true);
    let task = request.task_id;

    crate::schedule::ops::create_task(
        &store,
        adapters,
        request,
        markhor_contract::schedule_task::ScheduleCreator::Person,
        NOW,
    )
    .await
    .unwrap();
    let retries = store
        .write(move |tx| {
            let claim = crate::schedule::claim::claim_manual(tx, task, NOW, uuid::Uuid::now_v7())?;

            mark_unconfirmed(tx, claim.run.run_id)?;
            crate::schedule::settle::fail_pending(tx, "server restarted")?;

            retry_pending(tx, NOW)
        })
        .await
        .unwrap();

    assert_eq!(retries.len(), 1);
}

#[tokio::test]
async fn folder_contention_survives_restart_as_the_same_pending_send() {
    let (_dir, store, adapters, chat) = rig().await;
    let request = body(chat, true);
    let task = request.task_id;

    crate::schedule::ops::create_task(
        &store,
        adapters,
        request,
        markhor_contract::schedule_task::ScheduleCreator::Person,
        NOW,
    )
    .await
    .unwrap();
    let run = store
        .write(move |tx| {
            let claim = crate::schedule::claim::claim_manual(tx, task, NOW, uuid::Uuid::now_v7())?;

            mark_folder_busy(tx, claim.run.run_id)?;

            Ok(claim.run.run_id)
        })
        .await
        .unwrap();
    let retries = store
        .write(|tx| {
            crate::schedule::settle::fail_pending(tx, "server restarted")?;

            retry_pending(tx, NOW)
        })
        .await
        .unwrap();

    assert_eq!(retries.len(), 1);
    assert_eq!(retries[0].run.run_id, run);
    assert_eq!(
        retries[0].run.state,
        markhor_contract::schedule_run::ScheduleRunState::Pending
    );
    assert_eq!(retries[0].run.ended_at, None);
}
#[tokio::test]
async fn an_overdue_pending_resume_expires_as_missed_after_restart() {
    let (_dir, store, adapters, chat) = rig().await;
    let mut request = body(chat, true);

    request.schedule = markhor_contract::schedule_plan::Schedule::Once {
        at: "2027-01-15T08:01".to_owned(),
    };
    request.catch_up_minutes = 1_440;
    let task = request.task_id;

    crate::schedule::ops::create_task(
        &store,
        adapters,
        request,
        markhor_contract::schedule_task::ScheduleCreator::Person,
        NOW,
    )
    .await
    .unwrap();
    let (fresh, stale) = store
        .write(move |tx| {
            let claim = crate::schedule::claim::claim_manual(tx, task, NOW, uuid::Uuid::now_v7())?;

            tx.execute("UPDATE schedule_runs SET operation_id = NULL", [])?;
            mark_folder_busy(tx, claim.run.run_id)?;

            Ok((
                retry_pending(tx, NOW + 60)?.len(),
                retry_pending(tx, NOW + 26 * 3600)?.len(),
            ))
        })
        .await
        .unwrap();

    assert_eq!((fresh, stale), (1, 0));
}

#[tokio::test]
async fn a_busy_run_past_its_catch_up_expires_while_the_server_runs() {
    let (_dir, store, adapters, chat) = rig().await;
    let mut request = body(chat, true);

    request.schedule = markhor_contract::schedule_plan::Schedule::Once {
        at: "2027-01-15T08:01".to_owned(),
    };
    request.catch_up_minutes = 1_440;
    let task = request.task_id;

    crate::schedule::ops::create_task(
        &store,
        adapters,
        request,
        markhor_contract::schedule_task::ScheduleCreator::Person,
        NOW,
    )
    .await
    .unwrap();
    let (fresh, stale) = store
        .write(move |tx| {
            let claim = crate::schedule::claim::claim_manual(tx, task, NOW, uuid::Uuid::now_v7())?;
            let run = claim.run.run_id;

            tx.execute("UPDATE schedule_runs SET operation_id = NULL", [])?;

            Ok((
                expire_if_overdue(tx, run, NOW + 60)?,
                expire_if_overdue(tx, run, NOW + 26 * 3600)?,
            ))
        })
        .await
        .unwrap();

    assert_eq!((fresh, stale), (false, true));
}

#[tokio::test]
async fn an_expired_resume_yields_the_missed_notice() {
    let (_dir, store, adapters, chat) = rig().await;
    let mut request = body(chat, true);

    request.schedule = markhor_contract::schedule_plan::Schedule::Once {
        at: "2027-01-15T08:01".to_owned(),
    };
    request.catch_up_minutes = 1_440;
    let task = request.task_id;

    crate::schedule::ops::create_task(
        &store,
        adapters,
        request,
        markhor_contract::schedule_task::ScheduleCreator::Person,
        NOW,
    )
    .await
    .unwrap();
    let (fresh, stale) = store
        .write(move |tx| {
            let claim = crate::schedule::claim::claim_manual(tx, task, NOW, uuid::Uuid::now_v7())?;
            let run = claim.run.run_id;
            let notice = |now| crate::schedule::send::expiry_notice(tx, run, now);

            tx.execute("UPDATE schedule_runs SET operation_id = NULL", [])?;

            Ok((notice(NOW + 60)?, notice(NOW + 26 * 3600)?))
        })
        .await
        .unwrap();

    assert_eq!(fresh, None);
    assert_eq!(stale, Some("Missed: late catch-up expired"));
}
