use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use zenro_contract::block::{Block, BlockKind};
use zenro_contract::command::CommandStatus;
use zenro_contract::ids::{BlockId, CommandId};

use crate::cache::cache_outbox::Disposition;
use crate::chat::chat_delivery_kit::{CHAT, ORIGIN, Rig, accepted, exhaust, rig};
use crate::chat::chat_live::reproject;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::{RowBody, SendState};
use crate::ffi::ffi_records_composer::SendResolution;
use crate::wire::wire_stub::{gone, ok};

const OK: &str = r#"{"environment_id":"01920000-0000-7000-8000-000000000001"}"#;

pub(crate) fn script(
    works: Arc<AtomicBool>,
) -> impl Fn(
    &crate::wire::wire_request::Request,
    usize,
) -> Result<crate::wire::wire_request::Reply, String>
+ Send
+ Sync
+ 'static {
    move |request, _| {
        if !request.path.ends_with("/resolve") {
            return accepted();
        }

        if works.load(Ordering::SeqCst) {
            return ok(OK);
        }

        gone(500)
    }
}

pub(crate) fn server_block(rig: &Rig, text: &str, status: CommandStatus) -> CommandId {
    let id = CommandId::new_v7();

    put(rig, id, text, status);

    id
}

pub(crate) fn put(rig: &Rig, id: CommandId, text: &str, status: CommandStatus) {
    let mut state = rig.ctx.lock();

    state.live.blocks.upsert(Block {
        block_id: BlockId(format!("cmd:{id}")),
        ordinal: 1,
        command_id: Some(id),
        run_id: None,
        rewound: None,
        kind: BlockKind::UserText {
            text: text.into(),
            status,
            recovery: None,
            attachments: Vec::new(),
            sent_at: None,
            bookmarked: false,
        },
    });
    reproject(CHAT, &mut state, None);
}

pub(crate) fn row_state(ctx: &crate::chat::chat_ctx::ChatCtx, id: &CommandId) -> Option<SendState> {
    match ctx
        .lock()
        .rows
        .get(&format!("cmd:{id}"))
        .map(|row| &row.body)
    {
        Some(RowBody::User { state, .. }) => Some(*state),
        _ => None,
    }
}

fn resolves(rig: &Rig) -> usize {
    rig.seen
        .lock()
        .unwrap()
        .iter()
        .filter(|request| request.path.ends_with("/resolve"))
        .count()
}

fn dispositions(rig: &Rig) -> Vec<Disposition> {
    rig.session
        .outbox
        .records(ORIGIN)
        .unwrap()
        .iter()
        .map(|each| each.disposition)
        .collect()
}

#[tokio::test(start_paused = true)]
async fn two_taps_on_send_again_make_one_replacement() {
    let rig = rig(script(Arc::new(AtomicBool::new(true))));
    let old = server_block(&rig, "run the tests", CommandStatus::DispatchUnknown);
    let id = old.to_string();
    let (first, second) = tokio::join!(
        rig.ctx.resolve_real(&id, SendResolution::SendAsNew),
        rig.ctx.resolve_real(&id, SendResolution::SendAsNew),
    );

    exhaust().await;

    assert_eq!(first.unwrap(), second.unwrap());
    assert_eq!(rig.posts(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_failed_cancel_is_reported_kept_and_never_makes_another_replacement() {
    let works = Arc::new(AtomicBool::new(false));
    let rig = rig(script(works.clone()));
    let old = server_block(&rig, "run the tests", CommandStatus::DispatchUnknown);
    let id = old.to_string();
    let first = rig.ctx.resolve_real(&id, SendResolution::SendAsNew).await;

    exhaust().await;
    assert!(first.is_err());
    assert_eq!(dispositions(&rig), [Disposition::ResolvePending]);

    works.store(true, Ordering::SeqCst);

    let again = rig
        .ctx
        .resolve_real(&id, SendResolution::SendAsNew)
        .await
        .unwrap();

    exhaust().await;

    assert_eq!(rig.posts(), 1);
    assert!(rig.commands()[0].contains(&again));
    assert_eq!(dispositions(&rig), [Disposition::CancelledUnknown]);
}

#[tokio::test(start_paused = true)]
async fn a_401_on_the_cancel_is_unpaired_not_success() {
    let rig = rig(|request, _| {
        if request.path.ends_with("/resolve") {
            return gone(401);
        }

        accepted()
    });
    let old = server_block(&rig, "run the tests", CommandStatus::DispatchUnknown);
    let result = rig
        .ctx
        .resolve_real(&old.to_string(), SendResolution::SendAsNew)
        .await;

    assert!(matches!(result, Err(CoreError::Unpaired)));
    assert!(rig.session.outbox.pending(ORIGIN).unwrap().is_empty());
    assert!(dispositions(&rig).is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_reconnect_finishes_a_cancel_that_never_landed() {
    let works = Arc::new(AtomicBool::new(false));
    let rig = rig(script(works.clone()));
    let old = server_block(&rig, "again", CommandStatus::DispatchUnknown);

    assert!(
        rig.ctx
            .resolve_real(&old.to_string(), SendResolution::SendAsNew)
            .await
            .is_err()
    );
    works.store(true, Ordering::SeqCst);
    rig.session.restore_outbox();
    exhaust().await;

    assert_eq!(dispositions(&rig), [Disposition::CancelledUnknown]);
    assert_eq!(rig.posts(), 1);
    assert!(resolves(&rig) >= 2);
}
