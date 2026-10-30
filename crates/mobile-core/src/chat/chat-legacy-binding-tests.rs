use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;

use crate::chat::chat_delivery_kit::{CHAT, ORIGIN, accepted, page_of, rig, user_block};
use crate::chat::chat_open::open;
use crate::ffi::ffi_records_chat::{RowBody, SendState};
use crate::ffi::ffi_records_composer::SendResolution;

const ORIGINAL: &str = "01920000-0000-7000-8000-0000000000e1";
const REPLACEMENT: &str = "01920000-0000-7000-8000-0000000000e2";

fn record(id: &str, extra: &str) -> String {
    format!(
        r#"{{"origin":"{ORIGIN}","conversation_id":"{CHAT}","command":{{"command_id":"{id}","kind":"queue_next","text":"hi","settings":{{"model":null}}}},{extra}}}"#
    )
}

/* the round 2 shape: the original is bound to its replacement */
fn round_2() -> String {
    format!(
        "[{},{}]",
        record(
            ORIGINAL,
            &format!(r#""disposition":"cancelled_unknown","replaced_by":"{REPLACEMENT}""#)
        ),
        record(REPLACEMENT, r#""disposition":"deliver","replaced_by":null"#)
    )
}

#[tokio::test(start_paused = true)]
async fn a_legacy_binding_survives_the_server_row_and_blocks_send_again() {
    let rig = rig(|_, _| accepted());

    std::fs::write(rig.dir.path().join("outbox.json"), round_2()).unwrap();
    rig.session.outbox.forget_cache();

    let ctx = open(rig.session.clone(), CHAT).unwrap();
    let original = CommandId(uuid::Uuid::parse_str(ORIGINAL).unwrap());

    ctx.install_page(page_of(&[user_block(
        original,
        "hi",
        CommandStatus::DispatchUnknown,
    )]));

    let replaced = {
        let state = ctx.lock();

        matches!(
            state
                .rows
                .get(&format!("cmd:{ORIGINAL}"))
                .map(|row| &row.body),
            Some(RowBody::User {
                state: SendState::UnknownReplaced,
                ..
            })
        )
    };

    assert!(replaced);

    let result = ctx.resolve_real(ORIGINAL, SendResolution::SendAsNew).await;

    assert!(result.is_err(), "no send again for a replaced original");
    assert!(
        rig.seen
            .lock()
            .unwrap()
            .iter()
            .all(|request| !request.path.ends_with("/send-again"))
    );

    let kept = rig.session.outbox.pending(ORIGIN).unwrap();

    assert!(
        kept.iter()
            .any(|each| each.id() == ORIGINAL && each.replaced_by.is_some()),
        "the binding is still there after the server row loaded"
    );
    assert!(
        ctx.lock()
            .live
            .pending
            .iter()
            .any(|each| each.command.command_id.to_string() == REPLACEMENT),
        "the replacement shows as its own record"
    );
}
