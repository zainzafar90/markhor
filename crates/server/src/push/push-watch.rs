use std::sync::Arc;
use std::time::Instant;

use markhor_contract::event::EventEnvelope;
use markhor_contract::ids::{ConversationId, Seq};
use rusqlite::{Connection, OptionalExtension, params};
use tokio::sync::watch;

use crate::journal::append::to_i64;
use crate::op_error::OpError;
use crate::push::hub::PushHub;
use crate::push::notice::{ChatFacts, PushNotice, notice_body, push_notice};
use crate::push::store::{StoredSubscription, list_subscriptions};
use crate::schedule::notice::task_title;

/* the journal types a push can come from */
const NOTICE_EVENTS: &str = "SELECT envelope FROM journal
    WHERE seq > ?1 AND seq <= ?2 AND conversation_id IS NOT NULL
    AND type IN ('run.ended', 'run.approval_requested', 'run.question_asked',
        'run.dispatch_unknown')
    ORDER BY seq";

/* starts at head: restarts never replay pushes */
pub async fn watch_events(hub: Arc<PushHub>, mut shutdown: watch::Receiver<bool>) {
    let store = hub.store.clone();
    let mut head = store.subscribe_head();
    let mut last = *head.borrow_and_update();

    loop {
        let upto = *head.borrow_and_update();
        let after = last;

        if upto > after {
            match store
                .read(move |conn| notice_events(conn, after, upto))
                .await
            {
                Ok(envelopes) => {
                    for envelope in envelopes {
                        notify(&hub, &envelope).await;
                    }

                    last = upto;
                }
                Err(error) => tracing::warn!(%error, last, "push watcher read failed; retrying"),
            }
        }

        tokio::select! {
            changed = head.changed() => if changed.is_err() { return },
            _ = shutdown.wait_for(|stop| *stop) => return,
        }
    }
}

fn notice_events(conn: &Connection, after: Seq, upto: Seq) -> Result<Vec<String>, OpError> {
    let mut statement = conn.prepare_cached(NOTICE_EVENTS)?;
    let rows = statement.query_map(params![to_i64(after)?, to_i64(upto)?], |row| row.get(0))?;

    Ok(rows.collect::<Result<_, _>>()?)
}

async fn notify(hub: &Arc<PushHub>, envelope: &str) {
    let parsed: EventEnvelope = match serde_json::from_str(envelope) {
        Ok(parsed) => parsed,
        Err(error) => {
            tracing::warn!(%error, "push watcher skipped an unreadable event");
            return;
        }
    };
    let Some(conversation_id) = parsed.conversation_id else {
        return;
    };

    if notice_body(&parsed.event).is_none() {
        return;
    }

    let command_id = parsed.command_id;
    let read = hub
        .store
        .read(move |conn| {
            Ok((
                chat_facts(conn, conversation_id)?,
                list_subscriptions(conn)?,
                task_title(conn, command_id)?,
            ))
        })
        .await;
    let (chat, subscriptions, title) = match read {
        Ok((Some(chat), subscriptions, title)) => (chat, subscriptions, title),
        Ok((None, ..)) => return,
        Err(error) => {
            tracing::warn!(%error, %conversation_id, "push skipped; cannot read chat");
            return;
        }
    };
    let Some(mut notice) = push_notice(conversation_id, &parsed.event, &chat) else {
        return;
    };

    if let Some(title) = title {
        notice.title = title;
    }

    for subscription in away_devices(hub, subscriptions, Some(conversation_id)) {
        hub.send(subscription, notice.clone());
    }
}

pub async fn notify_away(hub: &Arc<PushHub>, notice: PushNotice) {
    let conversation_id = notice.conversation_id;
    let subscriptions = match hub.store.read(|conn| list_subscriptions(conn)).await {
        Ok(subscriptions) => subscriptions,
        Err(error) => {
            tracing::warn!(%error, "push skipped; cannot read subscriptions");
            return;
        }
    };

    for subscription in away_devices(hub, subscriptions, conversation_id) {
        hub.send(subscription, notice.clone());
    }
}

/* no chat means nothing to be viewing */
fn away_devices(
    hub: &PushHub,
    subscriptions: Vec<StoredSubscription>,
    conversation_id: Option<ConversationId>,
) -> Vec<StoredSubscription> {
    let now = Instant::now();

    subscriptions
        .into_iter()
        .filter(|subscription| {
            conversation_id.is_none_or(|chat| {
                !hub.presence
                    .is_viewing(subscription.subscription_id, chat, now)
            })
        })
        .collect()
}

fn chat_facts(conn: &Connection, id: ConversationId) -> Result<Option<ChatFacts>, OpError> {
    let facts = conn
        .query_row(
            "SELECT archived_at IS NOT NULL FROM conversations WHERE conversation_id = ?1",
            [id.to_string()],
            |row| {
                Ok(ChatFacts {
                    archived: row.get(0)?,
                })
            },
        )
        .optional()?;

    Ok(facts)
}

#[cfg(test)]
#[path = "push-notice-privacy-tests.rs"]
mod privacy_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_finished_failed_and_needs_you_events_in_the_new_range_are_read() {
        let conn = Connection::open_in_memory().unwrap();
        let rows = [
            (1, Some("c"), "run.ended"),
            (2, Some("c"), "run.text"),
            (3, Some("c"), "run.approval_requested"),
            (4, None, "project.created"),
            (5, Some("c"), "run.question_asked"),
            (6, Some("c"), "run.dispatch_unknown"),
            (7, Some("c"), "run.ended"),
        ];

        conn.execute_batch(
            "CREATE TABLE journal (seq INTEGER PRIMARY KEY, conversation_id TEXT,
                type TEXT NOT NULL, envelope TEXT NOT NULL)",
        )
        .unwrap();

        for (seq, conversation, kind) in rows {
            conn.execute(
                "INSERT INTO journal VALUES (?1, ?2, ?3, ?4)",
                params![seq, conversation, kind, seq.to_string()],
            )
            .unwrap();
        }

        assert_eq!(notice_events(&conn, 1, 6).unwrap(), ["3", "5", "6"]);
    }
}
