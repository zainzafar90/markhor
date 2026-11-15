use markhor_contract::schedule_task::{ResumeOffer, ResumeOfferReply};

use crate::session::session_resume::resume_state;

fn reply(json: &str) -> ResumeOfferReply {
    serde_json::from_str(json).expect("reply decodes")
}

const ID: &str = "0193a000-0000-7000-8000-000000000001";

fn offer_json(armed: &str) -> String {
    format!(
        r#"{{"environment_id":"{ID}","offer":{{"run_id":"{ID}","resets_at":"2026-11-11T10:00:00Z"{armed}}}}}"#
    )
}

#[test]
fn no_offer_reads_as_not_offered_and_keeps_the_switch() {
    let state = resume_state(true, None);

    assert!(state.auto_resume);
    assert!(!state.offered);
    assert_eq!(state.armed, None);
}

#[test]
fn an_offer_without_a_waiting_resume_is_not_armed() {
    let offer: Option<ResumeOffer> = reply(&offer_json("")).offer;
    let state = resume_state(false, offer);

    assert!(state.offered);
    assert_eq!(state.resets_at.as_deref(), Some("2026-11-11T10:00:00Z"));
    assert_eq!(state.armed, None);
}

#[test]
fn a_waiting_resume_carries_its_task_and_time() {
    let armed = format!(r#","armed":{{"task_id":"{ID}","resumes_at":"2026-11-11T10:01:00Z"}}"#);
    let state = resume_state(true, reply(&offer_json(&armed)).offer);
    let waiting = state.armed.expect("armed");

    assert_eq!(waiting.task_id, ID);
    assert_eq!(waiting.resumes_at, "2026-11-11T10:01:00Z");
}

#[test]
fn a_mark_reply_updates_the_cached_chat_at_once() {
    use crate::inbox::inbox_kit::chat;
    use crate::session::session_state::State;
    use markhor_contract::conversation_marks::ConversationMarks;

    let mut state = State::new(crate::ffi::ffi_records::ConnectionState::Connected);
    let cached = chat(5);
    let id = cached.conversation_id;
    let marks = ConversationMarks {
        auto_resume: true,
        keep_on_deck: false,
        ..cached.marks.clone()
    };

    state.chats.push(cached);
    state.apply_marks(id, marks);

    assert!(state.chats[0].marks.auto_resume);
}
