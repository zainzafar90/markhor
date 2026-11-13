use std::future::pending;
use std::time::Duration;

use markhor_contract::ids::ProjectId;

use crate::ffi::ffi_error::CoreError;
use crate::newchat::newchat_kit::rig;
use crate::wire::wire_request::{Method, Reply};

const URL: &str = "https://h/o/r.git";

fn reply(status: u16, body: &str) -> Result<Reply, String> {
    Ok(Reply {
        status,
        body: body.to_owned(),
        retry_after_ms: None,
    })
}

#[tokio::test]
async fn a_server_cancel_is_silent_and_frees_the_project_id() {
    let body = r#"{"environment_id":"01a196a2-633a-7496-b428-a94a4c54a056","error":"clone_cancelled","message":"stopped"}"#;
    let rig = rig(move |_, _| reply(409, body));

    for _ in 0..2 {
        let result = rig
            .session
            .clone_project(URL.into(), String::new(), String::new())
            .await;

        assert!(matches!(result, Err(CoreError::Cancelled)), "{result:?}");
    }

    let ids: Vec<_> = rig
        .bodies("/v1/projects/clone")
        .iter()
        .map(|body| body["project_id"].as_str().unwrap().to_owned())
        .collect();

    assert_ne!(ids[0], ids[1]);
    assert_eq!(rig.session.clone_progress(), "");
}

#[tokio::test]
async fn cancel_stops_the_wait_and_tells_the_server_the_clone_id() {
    let rig = rig(|_, _| reply(204, ""));
    let id = ProjectId::new_v7();
    let stop = rig.session.clone_run.lock().unwrap().begin(id);

    rig.session.cancel_clone().await.unwrap();

    tokio::time::timeout(Duration::from_secs(1), stop.notified())
        .await
        .expect("the waiting clone is told to stop");

    let seen = rig.seen.lock().unwrap();
    let posted = seen.last().unwrap();

    assert_eq!(posted.method, Method::Post);
    assert_eq!(posted.path, format!("/v1/projects/{id}/clone-cancel"));
}

#[tokio::test]
async fn cancel_with_no_clone_sends_nothing() {
    let rig = rig(|_, _| reply(204, ""));

    rig.session.cancel_clone().await.unwrap();

    assert!(rig.seen.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_stopped_wait_drops_its_request() {
    let stop = tokio::sync::Notify::new();

    stop.notify_one();

    assert!(
        crate::newchat::newchat_clone_run::until_stopped(&stop, pending::<()>())
            .await
            .is_none()
    );
}

#[tokio::test]
async fn a_github_login_error_shows_the_server_message_as_is() {
    let message = "Run gh auth login on the server, then clone again.";
    let body = format!(
        r#"{{"environment_id":"01a196a2-633a-7496-b428-a94a4c54a056","error":"clone_auth_needed","message":"{message}"}}"#
    );
    let rig = rig(move |_, _| reply(422, &body));
    let result = rig
        .session
        .clone_project("zain/site".into(), String::new(), String::new())
        .await;

    match result {
        Err(CoreError::Rejected {
            code,
            message: shown,
            ..
        }) => {
            assert_eq!(code, "clone_auth_needed");
            assert_eq!(shown, message);
        }
        other => panic!("{other:?}"),
    }
}

#[tokio::test(start_paused = true)]
async fn cancel_during_a_retry_backoff_stops_further_attempts() {
    let rig = rig(|request, _| {
        if request.path.ends_with("/clone-cancel") {
            return reply(204, "");
        }

        crate::newchat::newchat_kit::down()
    });
    let session = rig.session.clone();
    let waiting = tokio::spawn(async move {
        session
            .clone_project(URL.into(), String::new(), String::new())
            .await
    });

    for _ in 0..5 {
        tokio::task::yield_now().await;
    }

    assert_eq!(rig.bodies("/v1/projects/clone").len(), 1);

    rig.session.cancel_clone().await.unwrap();

    let result = waiting.await.unwrap();

    assert!(matches!(result, Err(CoreError::Cancelled)), "{result:?}");
    assert_eq!(rig.bodies("/v1/projects/clone").len(), 1);
}
