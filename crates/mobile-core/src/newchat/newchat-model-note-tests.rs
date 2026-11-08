use crate::newchat::newchat_choices_kit::input;
use crate::newchat::newchat_kit::{accepted, created, down, rig, settle};
use crate::wire::wire_request::Reply;

#[tokio::test(start_paused = true)]
async fn two_failed_model_saves_are_each_told() {
    let rig = rig(|request, _| {
        if request.path.ends_with("/settings") {
            return down();
        }

        match request.path.ends_with("/commands") {
            true => accepted(),
            false => created(),
        }
    });
    let first = rig
        .session
        .create_chat(input(Some("claude-opus-5-5"), None))
        .await
        .unwrap();
    let second = rig
        .session
        .create_chat(input(Some("claude-opus-5-5"), None))
        .await
        .unwrap();

    settle().await;

    assert!(rig.session.take_model_note(&first).is_some());
    assert!(rig.session.take_model_note(&second).is_some());
}

#[tokio::test(start_paused = true)]
async fn a_lost_reply_does_not_claim_the_default() {
    let rig = rig(|request, _| {
        if request.path.ends_with("/settings") {
            return down();
        }

        match request.path.ends_with("/commands") {
            true => accepted(),
            false => created(),
        }
    });
    let chat = rig
        .session
        .create_chat(input(Some("claude-opus-5-5"), None))
        .await
        .unwrap();

    settle().await;

    let note = rig.session.take_model_note(&chat).unwrap();

    assert!(note.contains("could not be confirmed"));
    assert!(!note.contains("default"));
}

#[tokio::test(start_paused = true)]
async fn a_refused_model_save_says_the_default_is_used() {
    let refusal = r#"{"environment_id":null,"error":"invalid","message":"no"}"#;
    let rig = rig(move |request, _| {
        if request.path.ends_with("/settings") {
            return Ok(Reply {
                status: 400,
                body: refusal.to_owned(),
                retry_after_ms: None,
            });
        }

        match request.path.ends_with("/commands") {
            true => accepted(),
            false => created(),
        }
    });
    let chat = rig
        .session
        .create_chat(input(Some("claude-opus-5-5"), None))
        .await
        .unwrap();

    settle().await;

    let note = rig.session.take_model_note(&chat).unwrap();

    assert!(note.contains("uses the default"));
}
