use markhor_contract::ids::ConversationId;
use markhor_contract::timeline::TurnPreview;
use rusqlite::{OptionalExtension, params};

use crate::journal::append::to_i64;
use crate::op_error::OpError;
use crate::search::read::ensure_conversation;
use crate::store::handle::Store;

/* Zeron's caps */
const PROMPT_CHARS: usize = 160;
const REPLY_CHARS: usize = 200;

const PROMPT_SQL: &str = "SELECT substr(b.text, 1, 1000), q.run_id FROM blocks b
    LEFT JOIN command_states q ON q.command_id = b.command_id
    WHERE b.conversation_id = ?1 AND b.ordinal = ?2 AND b.kind = 'user_text' AND b.rewind_id IS NULL";

const NEXT_TURN_SQL: &str = "SELECT MIN(ordinal) FROM blocks
    WHERE conversation_id = ?1 AND kind = 'user_text' AND rewind_id IS NULL AND ordinal > ?2";

const REPLY_SQL: &str = "SELECT substr(text, 1, 1000) FROM blocks
    WHERE conversation_id = ?1 AND kind = 'assistant_text' AND ordinal > ?2 AND ordinal < ?3
      AND rewind_id IS NULL AND run_id IS ?4
    ORDER BY ordinal LIMIT 1";

/* a preview reads as text, not markdown */
fn plain_words(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|line| !line.trim_start().starts_with("```"))
        .flat_map(str::split_whitespace)
        .map(|word| word.trim_matches(|c| matches!(c, '#' | '*' | '_' | '`' | '>' | '|')))
        .filter(|word| !word.is_empty() && *word != "-" && !word.chars().all(|c| c == '-'))
        .collect()
}

/* one plain line, cut at a char limit */
pub fn preview_line(text: &str, limit: usize) -> String {
    let line = plain_words(text).join(" ");

    if line.chars().count() <= limit {
        return line;
    }

    let cut: String = line.chars().take(limit - 1).collect();

    format!("{}…", cut.trim_end())
}

pub async fn read_preview(
    store: &Store,
    conversation_id: ConversationId,
    ordinal: u64,
) -> Result<TurnPreview, OpError> {
    let meta = store.meta();
    let at = to_i64(ordinal)?;

    store
        .read(move |conn| {
            let tx = conn.transaction()?;
            let chat = conversation_id.to_string();

            ensure_conversation(&tx, conversation_id)?;

            let (prompt, run): (String, Option<String>) = tx
                .query_row(PROMPT_SQL, params![chat, at], |row| {
                    Ok((row.get(0)?, row.get(1)?))
                })
                .optional()?
                .ok_or_else(|| OpError::not_found("no user message at that ordinal"))?;
            let next: Option<i64> =
                tx.query_row(NEXT_TURN_SQL, params![chat, at], |row| row.get(0))?;
            let reply: Option<String> = tx
                .query_row(
                    REPLY_SQL,
                    params![chat, at, next.unwrap_or(i64::MAX), run],
                    |row| row.get(0),
                )
                .optional()?;

            Ok(TurnPreview {
                environment_id: meta.environment_id,
                ordinal,
                prompt: preview_line(&prompt, PROMPT_CHARS),
                reply: reply.map(|text| preview_line(&text, REPLY_CHARS)),
            })
        })
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_text_is_one_line_without_an_ellipsis() {
        assert_eq!(preview_line("  fix\n\nthe   queue ", 160), "fix the queue");
    }

    #[test]
    fn markdown_marks_and_code_fences_are_dropped() {
        let reply = "## Edge cases\n\n- **Stale** `cursor` | ok |\n|---|\n```ts\nconst x = 1;\n```";

        assert_eq!(
            preview_line(reply, 160),
            "Edge cases Stale cursor ok const x = 1;"
        );
    }

    #[test]
    fn long_text_is_cut_to_the_limit_with_an_ellipsis() {
        let cut = preview_line(&"é".repeat(300), 160);

        assert_eq!(cut.chars().count(), 160);
        assert!(cut.ends_with('…'));
    }
}
