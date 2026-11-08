use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::cache::cache_outbox::Phase;
use crate::chat::chat_open::open;
use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_composer::SendResolution;
use crate::newchat::newchat_create::NewChat;
use crate::newchat::newchat_kit::{ORIGIN, accepted, down, rig, settle};
use crate::wire::wire_request::Reply;

fn refused() -> Result<Reply, String> {
    Ok(Reply {
        status: 403,
        body: include_str!("../../../contract/fixtures/reply-error-hub-only.json").to_owned(),
        retry_after_ms: None,
    })
}

#[tokio::test(start_paused = true)]
async fn a_refused_new_chat_create_offers_no_retry() {
    let up = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&up);
    let rig = rig(
        move |request, _| match request.path.ends_with("/commands") {
            true => accepted(),
            false if flag.load(Ordering::SeqCst) => refused(),
            false => down(),
        },
    );
    let input = NewChat::parse(None, AgentKind::Claude, "first words".into(), Vec::new()).unwrap();

    let _ = rig.session.create_chat(input).await;

    let held = rig.session.outbox.pending(ORIGIN).unwrap()[0].clone();
    let ctx = open(Arc::clone(&rig.session), &held.conversation_id).unwrap();

    up.store(true, Ordering::SeqCst);
    ctx.resolve_real(&held.id(), SendResolution::Retry)
        .await
        .unwrap();
    settle().await;

    let kept = rig.session.outbox.pending(ORIGIN).unwrap();
    let cards = rig.session.inbox_snapshot().cards;

    assert_eq!(kept[0].phase, Phase::Held);
    assert!(kept[0].rejected.is_some(), "a refusal is marked refused");
    assert!(!cards[0].fail_reason.as_deref().unwrap().contains("retry"));
}
