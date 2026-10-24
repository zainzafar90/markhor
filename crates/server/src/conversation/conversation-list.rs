use zenro_contract::block::{ConversationList, ConversationStatus, ConversationSummary};
use zenro_contract::ids::ConversationId;

use crate::command::receipt::{parse_harness, parse_uuid};
use crate::op_error::OpError;
use crate::store::handle::Store;

pub struct StatusFacts {
    pub awaiting_answer: bool,
    pub running: bool,
    pub needs_attention: bool,
    pub paused: bool,
    pub queued: bool,
}

/* a pending ask outranks its own running run */
pub fn summarize_status(facts: &StatusFacts) -> ConversationStatus {
    if facts.awaiting_answer {
        return ConversationStatus::NeedsAttention;
    }

    if facts.running {
        return ConversationStatus::Running;
    }

    if facts.needs_attention {
        return ConversationStatus::NeedsAttention;
    }

    if facts.paused {
        return ConversationStatus::Paused;
    }

    if facts.queued {
        return ConversationStatus::Queued;
    }

    ConversationStatus::Idle
}

pub async fn list_conversations(store: &Store) -> Result<ConversationList, OpError> {
    let meta = store.meta();

    store
        .read(move |conn| {
            let mut statement = conn.prepare_cached(
                "SELECT c.conversation_id, c.title, c.last_activity_at, c.queue_paused_reason, c.harness,
                    EXISTS (SELECT 1 FROM command_states s WHERE s.conversation_id = c.conversation_id
                            AND s.status IN ('dispatching', 'running')),
                    EXISTS (SELECT 1 FROM command_states s WHERE s.conversation_id = c.conversation_id
                            AND s.status = 'dispatch_unknown'),
                    EXISTS (SELECT 1 FROM command_states s WHERE s.conversation_id = c.conversation_id
                            AND s.status = 'queued'),
                    EXISTS (SELECT 1 FROM approvals a WHERE a.conversation_id = c.conversation_id
                            AND a.status = 'pending')
                    OR EXISTS (SELECT 1 FROM questions q WHERE q.conversation_id = c.conversation_id
                            AND q.status = 'pending')
                 FROM conversations c ORDER BY c.last_activity_at DESC",
            )?;
            let rows = statement.query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, bool>(5)?,
                    row.get::<_, bool>(6)?,
                    row.get::<_, bool>(7)?,
                    row.get::<_, bool>(8)?,
                ))
            })?;
            let mut conversations = Vec::new();

            for row in rows {
                let (id, title, last_activity_at, paused_reason, harness, running, unknown, queued, asking) =
                    row?;
                let facts = StatusFacts {
                    awaiting_answer: asking,
                    running,
                    needs_attention: unknown,
                    paused: paused_reason.is_some(),
                    queued,
                };

                conversations.push(ConversationSummary {
                    conversation_id: ConversationId(parse_uuid(&id)?),
                    title,
                    status: summarize_status(&facts),
                    last_activity_at,
                    queue_paused_reason: paused_reason,
                    harness: parse_harness(&harness)?,
                });
            }

            Ok(ConversationList {
                environment_id: meta.environment_id,
                conversations,
            })
        })
        .await
}
