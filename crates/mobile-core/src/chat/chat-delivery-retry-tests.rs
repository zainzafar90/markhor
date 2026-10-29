use crate::chat::chat_delivery_kit::{ORIGIN, accepted, command, down, exhaust, rig};
use crate::ffi::ffi_records::ConnectionState;
use crate::ffi::ffi_records_chat::SendState;
use crate::ffi::ffi_records_composer::SendResolution;
use crate::session::session_events::LiveEvents;
use crate::stream::stream_source::StreamEvents;

#[tokio::test(start_paused = true)]
async fn a_returning_connection_re_arms_an_unconfirmed_send_with_the_same_id() {
    let rig = rig(|_, count| if count <= 8 { down() } else { accepted() });
    let sent = command("later");
    let id = sent.command_id;

    rig.ctx.queue_pending(sent).unwrap();
    exhaust().await;
    assert_eq!(rig.state_of(&id), Some(SendState::Unconfirmed));

    let epoch = rig.session.lock().epoch;

    LiveEvents(rig.session.clone(), epoch).on_connection(ConnectionState::Connected);
    assert_eq!(rig.state_of(&id), Some(SendState::Sending));
    exhaust().await;

    assert_eq!(rig.state_of(&id), Some(SendState::Sent));
    assert!(
        rig.commands()
            .iter()
            .all(|body| body.contains(&id.to_string()))
    );
    assert!(rig.session.outbox.pending(ORIGIN).unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn retrying_an_unconfirmed_send_never_removes_it_from_disk_first() {
    let rig = rig(|_, _| down());
    let sent = command("keep");
    let id = sent.command_id;

    rig.ctx.queue_pending(sent).unwrap();
    exhaust().await;

    /* a blocked temp file fails every write, removal included */
    std::fs::create_dir(rig.dir.path().join("outbox.json.tmp")).unwrap();

    let retried = rig
        .ctx
        .resolve_real(&id.to_string(), SendResolution::Retry)
        .await;

    assert!(retried.is_err());
    assert_eq!(rig.session.outbox.pending(ORIGIN).unwrap().len(), 1);
    assert_eq!(rig.state_of(&id), Some(SendState::Unconfirmed));
    assert!(
        std::fs::read_to_string(rig.dir.path().join("outbox.json"))
            .unwrap()
            .contains(&id.to_string())
    );
}

#[tokio::test(start_paused = true)]
async fn a_retry_keeps_the_same_id_and_delivers_once_the_server_answers() {
    let rig = rig(|_, count| if count <= 8 { down() } else { accepted() });
    let sent = command("same");
    let id = sent.command_id;

    rig.ctx.queue_pending(sent).unwrap();
    exhaust().await;

    let used = rig
        .ctx
        .resolve_real(&id.to_string(), SendResolution::Retry)
        .await
        .unwrap();

    exhaust().await;

    assert_eq!(used, id.to_string());
    assert_eq!(rig.state_of(&id), Some(SendState::Sent));
}

#[tokio::test(start_paused = true)]
async fn a_server_side_unknown_message_can_be_sent_again_as_new() {
    use zenro_contract::block::{Block, BlockKind};
    use zenro_contract::command::CommandStatus;
    use zenro_contract::ids::{BlockId, CommandId};

    let rig = rig(|_, _| accepted());
    let old = CommandId::new_v7();

    rig.ctx.lock().live.blocks.upsert(Block {
        block_id: BlockId(format!("cmd:{old}")),
        ordinal: 1,
        command_id: Some(old),
        run_id: None,
        rewound: None,
        kind: BlockKind::UserText {
            text: "run the tests".into(),
            status: CommandStatus::DispatchUnknown,
            recovery: None,
            attachments: Vec::new(),
            sent_at: None,
            bookmarked: false,
        },
    });

    let used = rig
        .ctx
        .resolve_real(&old.to_string(), SendResolution::SendAsNew)
        .await
        .unwrap();

    exhaust().await;

    assert_ne!(used, old.to_string());
    assert_eq!(rig.posts(), 1);
    assert!(rig.commands()[0].contains("run the tests"));
    assert!(rig.commands()[0].contains(&used));
}
