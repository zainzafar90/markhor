use markhor_contract::command::{CommandKind, SubmitCommand};
use markhor_contract::event::{Event, TitleSource};
use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, params};

use crate::conversation::input::DEFAULT_TITLE;
use crate::journal::append::{NewEvent, append};
use crate::op_error::OpError;
use crate::store::open::EnvironmentMeta;

const MAX_AUTO_TITLE_CHARS: usize = 60;
const ELLIPSIS: char = '…';

pub fn title_source_text(source: TitleSource) -> &'static str {
    match source {
        TitleSource::Auto => "auto",
        TitleSource::User => "user",
    }
}

/* first non-empty line, collapsed, cut on a word */
pub fn auto_title(text: &str) -> Option<String> {
    let line = text.lines().map(collapse).find(|line| !line.is_empty())?;

    if line.chars().count() <= MAX_AUTO_TITLE_CHARS {
        return Some(line);
    }

    Some(cut_on_word(&line))
}

fn collapse(line: &str) -> String {
    line.split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/* leaves one character for the ellipsis */
fn cut_on_word(line: &str) -> String {
    let budget = MAX_AUTO_TITLE_CHARS - 1;
    let head: String = line.chars().take(budget + 1).collect();
    let kept = match head.rfind(' ') {
        Some(space) if space > 0 => head[..space].to_owned(),
        _ => head.chars().take(budget).collect(),
    };

    format!("{kept}{ELLIPSIS}")
}

/* first queue_next only; never over a rename */
pub fn title_first_message(
    conn: &Connection,
    meta: EnvironmentMeta,
    at: &str,
    conversation_id: ConversationId,
    body: &SubmitCommand,
    queue_position: u64,
) -> Result<(), OpError> {
    if body.kind != CommandKind::QueueNext || queue_position != 1 {
        return Ok(());
    }

    let Some(title) = auto_title(&body.text) else {
        return Ok(());
    };

    let changed = conn.execute(
        "UPDATE conversations SET title = ?2, title_source = 'auto'
         WHERE conversation_id = ?1 AND title = ?3 AND title_source IS NULL",
        params![conversation_id.to_string(), title, DEFAULT_TITLE],
    )?;

    if changed == 0 {
        return Ok(());
    }

    let event = Event::ConversationTitled {
        title,
        source: TitleSource::Auto,
    };

    append(conn, meta, at, titled_event(conversation_id, event))?;

    Ok(())
}

pub fn titled_event(conversation_id: ConversationId, event: Event) -> NewEvent {
    NewEvent {
        conversation_id,
        run_id: None,
        command_id: None,
        event,
    }
}

#[cfg(test)]
mod tests {
    use super::auto_title;

    #[test]
    fn takes_the_first_non_empty_line_collapsed() {
        let text = "\n   \n  Fix   the\tlogin \u{1b} test  \nsecond line";

        assert_eq!(auto_title(text).as_deref(), Some("Fix the login test"));
    }

    #[test]
    fn blank_text_keeps_the_default() {
        assert_eq!(auto_title(" \n\t\n"), None);
        assert_eq!(auto_title(""), None);
    }

    #[test]
    fn exactly_sixty_characters_stays_whole() {
        let text = "a".repeat(60);

        assert_eq!(auto_title(&text), Some(text));
    }

    #[test]
    fn long_lines_cut_on_a_word_boundary() {
        let text = "Please refactor the payment retry logic so that it backs off correctly";
        let title = auto_title(text).unwrap();

        assert_eq!(
            title,
            "Please refactor the payment retry logic so that it backs…"
        );
        assert!(title.chars().count() <= 60);
    }

    #[test]
    fn a_word_ending_at_the_budget_is_kept() {
        let text = format!("{} {}", "a".repeat(59), "tail");

        assert_eq!(auto_title(&text), Some(format!("{}…", "a".repeat(59))));
    }

    #[test]
    fn one_long_word_is_cut_hard() {
        let text = "é".repeat(80);
        let title = auto_title(&text).unwrap();

        assert_eq!(title, format!("{}…", "é".repeat(59)));
        assert_eq!(title.chars().count(), 60);
    }
}
