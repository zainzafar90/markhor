use super::*;
use crate::session::session_demo_kit::demo;

#[tokio::test]
async fn a_skip_applies_to_one_send_of_that_chat_only() {
    let session = demo().await;

    session.skip_idle_compaction_once("chat");

    assert!(!session.take_skip_idle("other", "hello"));
    assert!(session.take_skip_idle("chat", "hello"));
    assert!(!session.take_skip_idle("chat", "hello"));
}

#[tokio::test]
async fn a_compact_send_leaves_the_skip_for_the_next_message() {
    let session = demo().await;

    session.skip_idle_compaction_once("chat");

    assert!(!session.take_skip_idle("chat", "/compact"));
    assert!(session.take_skip_idle("chat", "next message"));
}

#[tokio::test]
async fn a_demo_server_hands_back_what_was_set() {
    let session = demo().await;
    let rule = ShelfRule {
        after_days: None,
        keep_open_prs: false,
    };

    assert!(!session.shelf_setting(None).await.unwrap().configured);

    let saved = session.set_shelf_setting(rule.clone(), None).await.unwrap();

    assert!(saved.configured);
    assert_eq!(session.shelf_setting(None).await.unwrap().rule, rule);

    assert_eq!(session.idle_mode(None).await.unwrap(), IdleMode::OnReturn);
    session.set_idle_mode(IdleMode::Never, None).await.unwrap();
    assert_eq!(session.idle_mode(None).await.unwrap(), IdleMode::Never);
}

#[tokio::test]
async fn a_choice_the_phone_does_not_offer_is_refused() {
    let session = demo().await;
    let odd = ShelfRule {
        after_days: Some(5),
        keep_open_prs: true,
    };

    assert!(session.set_shelf_setting(odd, None).await.is_err());
}
