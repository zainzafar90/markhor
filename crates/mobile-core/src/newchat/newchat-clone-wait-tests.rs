use serde_json::json;

use crate::ffi::ffi_error::CoreError;
use crate::newchat::newchat_kit::{down, rig};
use crate::wire::wire_request::{Reply, Request};

const URL: &str = "https://h/o/r.git";

fn project_reply(request: &Request) -> Result<Reply, String> {
    let sent: serde_json::Value = serde_json::from_str(request.body.as_deref().unwrap()).unwrap();
    let body = json!({
        "environment_id": "01a196a2-633a-7496-b428-a94a4c54a056",
        "replayed": true,
        "project": {
            "project_id": sent["project_id"],
            "name": "r",
            "path": "/Users/z/projects/r",
            "default_harness": "claude",
            "references": [],
            "created_at": "2026-11-13T00:00:00Z",
            "last_active_at": "2026-11-13T00:00:00Z",
        },
    });

    crate::wire::wire_stub::ok(&body.to_string())
}

fn sent_ids(rig: &crate::newchat::newchat_kit::Rig) -> Vec<String> {
    rig.bodies("/v1/projects/clone")
        .iter()
        .map(|body| body["project_id"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test(start_paused = true)]
async fn a_lost_clone_reply_waits_for_the_same_command_to_replay() {
    let rig = rig(|request, count| match count {
        1 | 2 => down(),
        _ => project_reply(request),
    });

    let project = rig
        .session
        .clone_project(URL.into(), String::new(), String::new())
        .await
        .unwrap();
    let ids = sent_ids(&rig);

    assert_eq!(project.name, "r");
    assert_eq!(ids.len(), 3);
    assert!(ids.iter().all(|id| *id == ids[0]));
}

#[tokio::test(start_paused = true)]
async fn an_unreachable_server_still_ends_in_a_clear_error() {
    let rig = rig(|_, _| down());

    let failed = rig
        .session
        .clone_project(URL.into(), String::new(), String::new())
        .await;

    assert!(matches!(failed, Err(CoreError::Offline { .. })));
    assert!(sent_ids(&rig).len() > 1);
}

#[tokio::test(start_paused = true)]
async fn a_refused_clone_is_not_sent_again() {
    let rig = rig(|_, _| {
        Ok(Reply {
            status: 409,
            body: r#"{"environment_id":"01a196a2-633a-7496-b428-a94a4c54a056","error":"path_exists","message":"taken"}"#
                .to_owned(),
            retry_after_ms: None,
        })
    });

    let failed = rig
        .session
        .clone_project(URL.into(), String::new(), String::new())
        .await;

    assert!(matches!(failed, Err(CoreError::Rejected { .. })));
    assert_eq!(sent_ids(&rig).len(), 1);
}
