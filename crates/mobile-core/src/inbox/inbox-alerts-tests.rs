use zenro_contract::conversation_outcome::LastRunOutcome;
use zenro_contract::event::RunEndStatus;

use super::*;
use crate::inbox::inbox_kit::{NOW, chat, snoozed_until, unread, waiting};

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
    let (alerts, keys) = attention_alerts(&rows, &HashSet::new(), NOW);

    assert_eq!(alerts.len(), 2);
    assert_eq!(keys.len(), 2);
    assert!(!alerts[0].failed);
    assert!(alerts[1].failed);
    assert_eq!(alerts[0].title, rows[2].title);
}

#[test]
fn a_chat_alerts_once_until_it_changes() {
    let rows = [waiting(3)];
    let (first, keys) = attention_alerts(&rows, &HashSet::new(), NOW);
    let (again, _) = attention_alerts(&rows, &keys, NOW);
    let mut asked_again = rows[0].clone();
    asked_again.last_activity_at = waiting(1).last_activity_at;
    let (next, _) = attention_alerts(&[asked_again], &keys, NOW);

    assert_eq!(first.len(), 1);
    assert!(again.is_empty());
    assert_eq!(next.len(), 1);
}

#[test]
fn needs_you_comes_before_failed_then_newest_first() {
    let rows = [failed(1), waiting(9), waiting(2)];
    let (alerts, _) = attention_alerts(&rows, &HashSet::new(), NOW);
    let ids: Vec<_> = alerts.iter().map(|each| each.id.clone()).collect();

    assert_eq!(ids[0], rows[2].conversation_id.to_string());
    assert_eq!(ids[1], rows[1].conversation_id.to_string());
    assert!(alerts[2].failed);
}

#[test]
fn shelved_chats_stay_quiet() {
    let rows = [snoozed_until(waiting(3), None)];

    assert!(attention_alerts(&rows, &HashSet::new(), NOW).0.is_empty());
}
