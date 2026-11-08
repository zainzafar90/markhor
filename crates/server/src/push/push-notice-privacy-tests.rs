use markhor_contract::event::{Event, RunEndStatus};

use super::*;

#[test]
fn lock_screen_titles_never_reveal_stored_user_messages_or_chat_titles() {
    let conn = Connection::open_in_memory().unwrap();
    let id = ConversationId::new_v7();
    let event = Event::RunEnded {
        status: RunEndStatus::Completed,
        error: None,
        reason: None,
        account: None,
    };

    conn.execute_batch(
        "CREATE TABLE conversations (conversation_id TEXT PRIMARY KEY, title TEXT,
             archived_at TEXT)",
    )
    .unwrap();

    for title in [
        "Confidential acquisition: buy Example Ltd".to_owned(),
        "é".repeat(300),
        "  ".to_owned(),
    ] {
        conn.execute(
            "INSERT OR REPLACE INTO conversations VALUES (?1, ?2, NULL)",
            params![id.to_string(), title],
        )
        .unwrap();

        let facts = chat_facts(&conn, id).unwrap().unwrap();
        let notice = push_notice(id, &event, &facts).unwrap();

        assert_eq!(notice.title, "Markhor");
        assert_eq!(notice.body, "Finished");
    }
}
