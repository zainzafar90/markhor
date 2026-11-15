use serde::Deserialize;

use super::*;
use crate::inbox::inbox_kit::chat;

/* the web tests read the same file */
const VECTORS: &str = include_str!("shelf-migrate-vectors.json");

#[derive(Deserialize)]
struct Side {
    after: String,
    keep_open_prs: bool,
}

#[derive(Deserialize)]
struct Server {
    configured: bool,
    #[serde(flatten)]
    side: Side,
}

#[derive(Deserialize)]
struct Vector {
    name: String,
    server: Server,
    local: Side,
    result: String,
}

fn rule_of(side: &Side) -> ShelfRule {
    ShelfRule {
        after_days: side.after.parse().ok(),
        keep_open_prs: side.keep_open_prs,
    }
}

fn name_of(migration: ShelfMigration) -> &'static str {
    match migration {
        ShelfMigration::Nothing => "nothing",
        ShelfMigration::AdoptServer => "adopt_server",
        ShelfMigration::PushLocal => "push_local",
    }
}

#[test]
fn every_shared_vector_gives_the_same_answer_as_the_web() {
    let vectors: Vec<Vector> = serde_json::from_str(VECTORS).unwrap();

    assert!(vectors.len() >= 7);

    for vector in &vectors {
        let server = ShelfServerSetting {
            configured: vector.server.configured,
            rule: rule_of(&vector.server.side),
        };

        assert_eq!(
            name_of(shelf_migration(server, rule_of(&vector.local))),
            vector.result,
            "{}",
            vector.name
        );
    }
}

fn kept(minutes: i64, on: bool) -> ConversationSummary {
    let mut item = chat(minutes);

    item.marks.keep_on_deck = on;

    item
}

#[test]
fn only_known_chats_the_server_has_not_marked_are_sent() {
    let (fresh, marked, other) = (kept(5, false), kept(6, true), kept(7, false));
    let local = vec![
        fresh.conversation_id.to_string(),
        marked.conversation_id.to_string(),
        "an-id-from-another-server".to_owned(),
    ];
    let chats = vec![fresh.clone(), marked.clone(), other];

    assert_eq!(
        kept_to_mark(&local, &chats),
        vec![fresh.conversation_id.to_string()]
    );
    assert_eq!(known_chats(&local, &chats).len(), 2);
}
