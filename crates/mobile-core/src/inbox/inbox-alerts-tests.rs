use markhor_contract::conversation_outcome::LastRunOutcome;
use markhor_contract::event::RunEndStatus;

use super::*;
use crate::inbox::inbox_kit::{NOW, chat, snoozed_until, unread, waiting};

const PAIRING: &str = "pairing-1";

fn failed(ago: i64) -> ConversationSummary {
    let mut each = unread(ago);

    each.last_run_outcome = Some(LastRunOutcome {
        status: RunEndStatus::Failed,
        reason: None,
    });

    each
}

#[test]
fn only_needs_you_and_failed_chats_alert() {
    let rows = [chat(1), unread(2), waiting(3), failed(4)];
    let (alerts, keys) = attention_alerts(&rows, &HashSet::new(), NOW, PAIRING);

    assert_eq!(alerts.len(), 2);
    assert_eq!(keys.len(), 2);
    assert!(!alerts[0].failed);
    assert!(alerts[1].failed);
    assert_eq!(alerts[0].pairing_id, PAIRING);
}

#[test]
fn a_chat_alerts_once_until_it_asks_again() {
    let rows = [waiting(3)];
    let (first, keys) = attention_alerts(&rows, &HashSet::new(), NOW, PAIRING);
    let (again, _) = attention_alerts(&rows, &keys, NOW, PAIRING);
    let mut asked_again = rows[0].clone();
    asked_again.output_seq = 12;
    let (next, _) = attention_alerts(&[asked_again], &keys, NOW, PAIRING);

    assert_eq!(first.len(), 1);
    assert!(again.is_empty());
    assert_eq!(next.len(), 1);
}

#[test]
fn a_rename_or_other_activity_does_not_tell_the_same_ask_again() {
    let rows = [waiting(30)];
    let (_, keys) = attention_alerts(&rows, &HashSet::new(), NOW, PAIRING);
    let mut renamed = rows[0].clone();

    renamed.title = "Renamed while waiting".to_owned();
    renamed.last_activity_at = waiting(1).last_activity_at;

    assert!(
        attention_alerts(&[renamed], &keys, NOW, PAIRING)
            .0
            .is_empty()
    );
}

#[test]
fn an_alert_never_carries_the_title_the_server_made_from_the_first_message() {
    let mut rows = [waiting(3)];

    rows[0].title = "Delete prod database password hunter2".to_owned();

    let (alerts, keys) = attention_alerts(&rows, &HashSet::new(), NOW, PAIRING);
    let shown = format!("{alerts:?}{keys:?}");

    assert!(!shown.contains("hunter2"));
    assert!(!shown.contains("Delete"));
}

#[test]
fn needs_you_comes_before_failed_then_newest_first() {
    let rows = [failed(1), waiting(9), waiting(2)];
    let (alerts, _) = attention_alerts(&rows, &HashSet::new(), NOW, PAIRING);
    let ids: Vec<_> = alerts.iter().map(|each| each.id.clone()).collect();

    assert_eq!(ids[0], rows[2].conversation_id.to_string());
    assert_eq!(ids[1], rows[1].conversation_id.to_string());
    assert!(alerts[2].failed);
}

#[test]
fn shelved_chats_stay_quiet() {
    let rows = [snoozed_until(waiting(3), None)];

    assert!(
        attention_alerts(&rows, &HashSet::new(), NOW, PAIRING)
            .0
            .is_empty()
    );
}
