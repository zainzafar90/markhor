use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{ConversationId, ProjectId};
use markhor_contract::schedule_plan::ScheduleTarget;
use markhor_contract::schedule_task::{CreateScheduleTask, ScheduleCreator};
use markhor_contract::write::ConversationMode;

use crate::conversation::acp::rig::{adapters, id};
use crate::op_error::OpError;
use crate::schedule::ops::create_task;
use crate::schedule::task_row::find_task;
use crate::schedule::test_rig::{NOW, body, rig};
use crate::store::handle::Store;

async fn with_project(store: &Store) -> ProjectId {
    let project = ProjectId::new_v7();

    store
        .write(move |tx| {
            tx.execute(
                "INSERT INTO projects (project_id, name, path, default_harness, created_at,
                     last_active_at) VALUES (?1, 'p', '/tmp', 'fake', 'now', 'now')",
                [project.to_string()],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    project
}

fn acp_body(
    project: ProjectId,
    harness: Option<Harness>,
    acp_agent: Option<AcpAgentId>,
) -> CreateScheduleTask {
    CreateScheduleTask {
        target: ScheduleTarget::NewChat {
            project_id: project,
            mode: ConversationMode::Worktree,
            harness,
            acp_agent,
            model: None,
            effort: None,
        },
        ..body(ConversationId::new_v7(), false)
    }
}

async fn create(harness: Option<Harness>, acp_agent: Option<AcpAgentId>) -> Result<(), OpError> {
    let (_dir, store, _, _) = rig().await;
    let project = with_project(&store).await;
    let (view, _) = create_task(
        &store,
        std::sync::Arc::new(adapters()),
        acp_body(project, harness, acp_agent),
        ScheduleCreator::Person,
        NOW,
    )
    .await?;
    let stored = store
        .read(move |conn| find_task(conn, view.task_id))
        .await?
        .unwrap();

    match stored.target {
        ScheduleTarget::NewChat { acp_agent, .. } => assert_eq!(acp_agent, Some(id("hermes"))),
        other => panic!("not a new chat: {other:?}"),
    }

    Ok(())
}

#[tokio::test]
async fn a_task_may_name_a_configured_acp_agent_and_keeps_it() {
    create(Some(Harness::Acp), Some(id("hermes")))
        .await
        .unwrap();
}

#[tokio::test]
async fn a_task_naming_an_unknown_acp_agent_is_refused() {
    assert!(
        create(Some(Harness::Acp), Some(id("gemini")))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn an_acp_task_without_an_agent_or_an_agent_without_acp_is_refused() {
    assert!(create(Some(Harness::Acp), None).await.is_err());
    assert!(
        create(Some(Harness::Fake), Some(id("hermes")))
            .await
            .is_err()
    );
    assert!(create(None, Some(id("hermes"))).await.is_err());
}

#[tokio::test]
async fn a_project_with_an_acp_default_needs_no_agent_on_its_tasks() {
    let (_dir, store, _, _) = rig().await;
    let project = ProjectId::new_v7();

    store
        .write(move |tx| {
            tx.execute(
                "INSERT INTO projects (project_id, name, path, default_harness, created_at,
                     last_active_at, default_acp_agent) VALUES (?1, 'p', '/tmp', 'acp', 'now',
                     'now', 'hermes')",
                [project.to_string()],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    for harness in [None, Some(Harness::Acp)] {
        create_task(
            &store,
            std::sync::Arc::new(adapters()),
            acp_body(project, harness, None),
            ScheduleCreator::Person,
            NOW,
        )
        .await
        .unwrap();
    }
}
