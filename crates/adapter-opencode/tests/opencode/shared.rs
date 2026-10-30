use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus};

use crate::fake_opencode::{collect, ended, fake, fast_timeouts, session_of, text_of};

#[tokio::test]
async fn stream_drop_recovers_from_messages_without_resending() {
    let fake = fake("drop-turn");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());
    let events = collect(&mut handle).await;

    let usage = events
        .iter()
        .filter(|event| matches!(event, AdapterEvent::Usage(_)))
        .count();

    assert_eq!(text_of(&events), "Hello world");
    assert_eq!(usage, 1);
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
    assert_eq!(fake.calls("POST", "/api/session/ses_fake1/prompt").len(), 1);
    assert_eq!(fake.calls("GET", "/api/event").len(), 2);
    assert!(
        !fake
            .calls("GET", "/api/session/ses_fake1/message?order=desc&limit=200")
            .is_empty()
    );
}

#[tokio::test]
async fn concurrent_turns_on_one_server_keep_their_own_events() {
    let fake = fake("slow-turn");
    let adapter = fake.adapter(fast_timeouts());

    let mut first = adapter.start_turn(fake.request()).unwrap();
    let mut second = adapter.start_turn(fake.request()).unwrap();

    let (first, second) = tokio::join!(collect(&mut first), collect(&mut second));

    for events in [&first, &second] {
        let session = session_of(events);

        assert_eq!(text_of(events), format!("Hello from {session}"));
        assert!(matches!(
            ended(events),
            AdapterEvent::Ended {
                status: TurnEndStatus::Completed,
                ..
            }
        ));
    }

    assert_ne!(session_of(&first), session_of(&second));
    assert_eq!(fake.calls("GET", "/api/info").len(), 1, "one shared server");
}

#[tokio::test]
async fn a_dead_server_is_restarted_for_the_next_turn() {
    let dying = fake("silent-turn");
    let healthy = fake("text-turn");
    let adapter = dying.adapter(fast_timeouts());

    let mut handle = adapter.start_turn(dying.request()).unwrap();

    collect(&mut handle).await;

    let mut handle = adapter.start_turn(healthy.request()).unwrap();
    let events = collect(&mut handle).await;

    assert_eq!(text_of(&events), "Hello there!");
    assert_ne!(dying.logged_pid("pid"), healthy.logged_pid("pid"));
}

#[tokio::test]
async fn turns_report_the_shared_server_group() {
    let fake = fake("text-turn");
    let adapter = fake.adapter(fast_timeouts());

    let mut first = adapter.start_turn(fake.request()).unwrap();

    collect(&mut first).await;

    let second = adapter.start_turn(fake.request()).unwrap();
    let group = u32::try_from(fake.logged_pid("pid")).unwrap();

    assert_eq!(first.process_group, Some(group));
    assert_eq!(second.process_group, Some(group));
    assert_eq!(fake.calls("GET", "/api/info").len(), 1, "one shared server");
}
