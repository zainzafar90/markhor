use markhor_contract::harness::Harness;
use markhor_contract::ids::ProjectId;

use crate::ffi::ffi_records::AgentKind;
use crate::newchat::newchat_kit::rig;
use crate::wire::wire_api_chat::models;
use crate::wire::wire_stub::ok;

const MODELS: &str = include_str!("../../../contract/fixtures/reply-models.json");

#[tokio::test(start_paused = true)]
async fn a_list_asks_for_a_project_only_when_given_one() {
    let rig = rig(|_, _| ok(MODELS));
    let transport = rig.session.transport().unwrap();
    let project = ProjectId::new_v7();

    models(&transport, Harness::Opencode, Some(project))
        .await
        .unwrap();
    models(&transport, Harness::Opencode, None).await.unwrap();

    let paths: Vec<String> = rig
        .seen
        .lock()
        .unwrap()
        .iter()
        .map(|request| request.path.clone())
        .collect();

    assert_eq!(
        paths,
        [
            format!("/v1/models?harness=opencode&project={project}"),
            "/v1/models?harness=opencode".to_owned(),
        ]
    );
}

#[tokio::test(start_paused = true)]
async fn a_new_chat_list_asks_for_its_project_and_keeps_the_saved_list_clean() {
    let rig = rig(|_, _| ok(MODELS));
    let project = ProjectId::new_v7();

    rig.session
        .new_chat_models_in(AgentKind::Opencode, Some(project.to_string()))
        .await
        .unwrap();

    let paths: Vec<String> = rig
        .seen
        .lock()
        .unwrap()
        .iter()
        .map(|request| request.path.clone())
        .collect();

    assert_eq!(
        paths,
        [format!("/v1/models?harness=opencode&project={project}")]
    );
    assert_eq!(rig.session.saved_new_chat_models(AgentKind::Opencode), None);
}

#[tokio::test(start_paused = true)]
async fn a_bad_project_id_is_refused() {
    let rig = rig(|_, _| ok(MODELS));

    assert!(
        rig.session
            .new_chat_models_in(AgentKind::Opencode, Some("nope".into()))
            .await
            .is_err()
    );
}
