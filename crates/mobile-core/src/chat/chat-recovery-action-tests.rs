use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;

use crate::chat::chat_composer::resolutions_for;
use crate::chat::chat_delivery_kit::{accepted, command, ok, rig};
use crate::chat::chat_delivery_pages_kit::{row_state, server_has};
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::SendState;
use crate::ffi::ffi_records_composer::SendResolution;
use crate::wire::wire_request::Reply;

const NEW_ID: &str = "01920000-0000-7000-8000-00000000c0a2";
const ENV: &str = "01920000-0000-7000-8000-000000000001";
const STEER_MESSAGE: &str = "a steer cannot be sent again; send a new message instead";

#[tokio::test(start_paused = true)]
async fn an_interrupted_run_has_its_own_state_and_retry_asks_the_server() {
    let rig = rig(|request, _| match request.path.ends_with("/send-again") {
        true => ok(&format!(
            r#"{{"command_id":"{NEW_ID}","environment_id":"{ENV}"}}"#
        )),
        false => accepted(),
    });
    let stopped = CommandId::new_v7();

    server_has(&rig, stopped, "long job", CommandStatus::Interrupted);

    assert_eq!(row_state(&rig, &stopped), Some(SendState::Interrupted));
    assert_eq!(
        resolutions_for(SendState::Interrupted),
        vec![SendResolution::Retry]
    );

    let used = rig
        .ctx
        .resolve_real(&stopped.to_string(), SendResolution::Retry)
        .await
        .unwrap();

    assert_eq!(used, NEW_ID);
    assert_eq!(rig.posts(), 0, "the phone submits nothing itself");
}

#[tokio::test(start_paused = true)]
async fn retry_on_an_acknowledgement_only_interrupted_row_asks_the_server() {
    let rig = rig(|request, _| match request.path.ends_with("/send-again") {
        true => ok(&format!(
            r#"{{"command_id":"{NEW_ID}","environment_id":"{ENV}"}}"#
        )),
        false => accepted(),
    });
    let item = command("long job");
    let id = item.command_id.to_string();

    rig.ctx.queue_pending(item).unwrap();
    rig.ctx.pending_state(&id, SendState::Interrupted);

    let used = rig.ctx.resolve_real(&id, SendResolution::Retry).await;

    assert_eq!(used.unwrap(), NEW_ID);
}

#[tokio::test(start_paused = true)]
async fn send_again_on_a_steer_surfaces_the_servers_reason() {
    let rig = rig(|request, _| {
        if !request.path.ends_with("/send-again") {
            return accepted();
        }

        Ok(Reply {
            status: 400,
            body: format!(
                r#"{{"environment_id":null,"error":"invalid","message":"{STEER_MESSAGE}"}}"#
            ),
            retry_after_ms: None,
        })
    });
    let steer = CommandId::new_v7();

    server_has(&rig, steer, "nudge", CommandStatus::DispatchUnknown);

    let result = rig
        .ctx
        .resolve_real(&steer.to_string(), SendResolution::SendAsNew)
        .await;

    assert!(
        matches!(&result, Err(CoreError::Rejected { message, .. }) if message == STEER_MESSAGE),
        "{result:?}"
    );
}
