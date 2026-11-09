use super::session_demo_kit::{card_titled, demo};
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::ConnectionState;
use crate::ffi::ffi_records_inbox::CardStatus;

#[tokio::test]
async fn deny_works_from_the_card_ask_alone_in_any_connected_or_offline_state() {
    for state in [
        ConnectionState::Connected,
        ConnectionState::Reconnecting,
        ConnectionState::Offline,
        ConnectionState::Suspended,
    ] {
        let session = demo().await;
        let card = card_titled(&session, "Dark mode toggle");
        let ask = card.ask.clone().unwrap();
        let approval = ask.approval_id.clone().unwrap();

        assert_eq!(ask.question_id, None);
        session.set_connection(state);
        session
            .decide_approval(&approval, false, None)
            .await
            .unwrap();
        session.refresh_list().await.unwrap();

        assert_eq!(
            card_titled(&session, "Dark mode toggle").status,
            CardStatus::Stopped,
            "{state:?}"
        );
    }
}

#[tokio::test]
async fn deny_without_detail_is_refused_only_when_unpaired() {
    let session = demo().await;
    let card = card_titled(&session, "Dark mode toggle");
    let approval = card.ask.unwrap().approval_id.unwrap();

    session.forget().unwrap();

    assert!(matches!(
        session.decide_approval(&approval, false, None).await,
        Err(CoreError::Unpaired)
    ));
}

#[tokio::test]
async fn allow_from_the_card_ask_alone_stays_refused() {
    let session = demo().await;
    let card = card_titled(&session, "Dark mode toggle");
    let approval = card.ask.unwrap().approval_id.unwrap();

    assert!(matches!(
        session.decide_approval(&approval, true, None).await,
        Err(CoreError::Invalid { .. })
    ));
}

#[tokio::test]
async fn the_demo_fills_the_ask_ids_for_both_kinds() {
    let session = demo().await;
    let approval = card_titled(&session, "Regenerate the lockfile")
        .ask
        .unwrap();
    let question = card_titled(&session, "Pick a test runner").ask.unwrap();

    assert!(approval.approval_id.is_some() && approval.question_id.is_none());
    assert!(question.question_id.is_some() && question.approval_id.is_none());
}
