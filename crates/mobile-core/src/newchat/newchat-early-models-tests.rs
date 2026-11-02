use crate::ffi::ffi_records::AgentKind;
use crate::newchat::newchat_kit::{down, rig, settle};
use crate::wire::wire_request::Request;
use crate::wire::wire_stub::ok;

const MODELS: &str = include_str!("../../../contract/fixtures/reply-models.json");

fn fetches(seen: &[Request]) -> usize {
    seen.iter()
        .filter(|request| request.path == "/v1/models")
        .count()
}

#[tokio::test(start_paused = true)]
async fn connecting_saves_every_agents_list() {
    let rig = rig(|_, _| ok(MODELS));
    let epoch = rig.session.lock().epoch;

    rig.session.fetch_models_early(epoch);
    settle().await;

    assert!(
        rig.session
            .saved_new_chat_models(AgentKind::Claude)
            .is_some()
    );
    assert!(
        rig.session
            .saved_new_chat_models(AgentKind::Codex)
            .is_some()
    );
}

#[tokio::test(start_paused = true)]
async fn a_fresh_list_is_not_fetched_again() {
    let rig = rig(|_, _| ok(MODELS));
    let epoch = rig.session.lock().epoch;

    rig.session.fetch_models_early(epoch);
    settle().await;
    rig.session.fetch_models_early(epoch);
    settle().await;

    assert_eq!(fetches(&rig.seen.lock().unwrap()), 1);
}

#[tokio::test(start_paused = true)]
async fn one_agents_refresh_does_not_count_as_a_full_fetch() {
    let rig = rig(|_, _| ok(MODELS));
    let epoch = rig.session.lock().epoch;

    rig.session.new_chat_models(AgentKind::Codex).await.unwrap();
    rig.session.fetch_models_early(epoch);
    settle().await;

    assert_eq!(fetches(&rig.seen.lock().unwrap()), 1);
}

#[tokio::test(start_paused = true)]
async fn a_failed_fetch_keeps_the_saved_lists() {
    let rig = rig(|request, count| {
        if request.path == "/v1/models" && count > 1 {
            return down();
        }

        ok(MODELS)
    });
    let epoch = rig.session.lock().epoch;
    let saved = rig.session.new_chat_models(AgentKind::Codex).await.unwrap();

    rig.session.fetch_models_early(epoch);
    settle().await;

    assert_eq!(
        rig.session.saved_new_chat_models(AgentKind::Codex),
        Some(saved)
    );
}

#[tokio::test(start_paused = true)]
async fn an_old_pairings_reply_is_not_saved() {
    let rig = rig(|_, _| ok(MODELS));
    let epoch = rig.session.lock().epoch;

    rig.session.fetch_models_early(epoch + 1);
    settle().await;

    assert_eq!(rig.session.saved_new_chat_models(AgentKind::Codex), None);
}

#[tokio::test(start_paused = true)]
async fn a_wipe_forgets_that_lists_were_fetched() {
    let rig = rig(|_, _| ok(MODELS));
    let epoch = rig.session.lock().epoch;

    rig.session.fetch_models_early(epoch);
    settle().await;
    rig.session.wipe_caches(epoch).unwrap();
    rig.session.fetch_models_early(epoch);
    settle().await;

    assert_eq!(fetches(&rig.seen.lock().unwrap()), 2);
}
