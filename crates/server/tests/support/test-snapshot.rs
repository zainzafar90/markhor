use std::path::Path;

use markhor_contract::ids::ConversationId;
use rusqlite::types::Value as SqlValue;
use serde_json::{Value, json};

use crate::support::client::Client;
use crate::support::recovery::database;

const TABLES: [&str; 14] = [
    "SELECT * FROM command_states ORDER BY command_id",
    "SELECT * FROM approvals ORDER BY approval_id",
    "SELECT * FROM questions ORDER BY question_id",
    "SELECT * FROM conversations ORDER BY conversation_id",
    "SELECT * FROM blocks ORDER BY conversation_id, ordinal",
    "SELECT * FROM projects ORDER BY project_id",
    "SELECT * FROM project_references ORDER BY project_id, position",
    "SELECT * FROM worktrees ORDER BY worktree_id",
    "SELECT * FROM usage_checkpoints ORDER BY conversation_id, native_session_id",
    "SELECT * FROM usage_limits ORDER BY harness",
    "SELECT * FROM imported_sessions ORDER BY conversation_id",
    "SELECT * FROM todo_lists ORDER BY conversation_id",
    "SELECT * FROM chat_sessions ORDER BY conversation_id, harness, acp_agent, account_id",
    "SELECT * FROM account_limits ORDER BY account_id",
];

/* everything a reader can see, plus raw projections */
pub async fn snapshot(client: &Client, dir: &Path, queries: &[&str]) -> Value {
    let list = client.get("/v1/conversations").await.value();
    let mut pages = Vec::new();

    for summary in list["conversations"].as_array().unwrap() {
        let id: ConversationId =
            serde_json::from_value(summary["conversation_id"].clone()).unwrap();

        pages.push(all_pages(client, id).await);
    }

    let mut searches = Vec::new();

    for query in queries {
        searches.push(client.get(&format!("/v1/search?q={query}")).await.value());
    }

    json!({
        "list": list,
        "archived": client.get("/v1/conversations?archived=true").await.value(),
        "projects": client.get("/v1/projects").await.value(),
        "limits": client.get("/v1/usage/limits").await.value(),
        "pages": pages,
        "searches": searches,
        "tables": TABLES.iter().map(|sql| table(dir, sql)).collect::<Vec<_>>(),
    })
}

async fn all_pages(client: &Client, id: ConversationId) -> Vec<Value> {
    let mut pages = Vec::new();
    let mut cursor = String::new();

    loop {
        let reply = client
            .get(&format!("/v1/conversations/{id}/blocks?limit=3{cursor}"))
            .await;

        assert_eq!(reply.status, 200, "{}", reply.body);

        let page = reply.value();
        let next = page["next_before"].as_u64();

        pages.push(page);

        let Some(next) = next else {
            return pages;
        };

        cursor = format!("&before={next}");
    }
}

fn table(dir: &Path, sql: &str) -> Value {
    let conn = database(dir);
    let mut statement = conn.prepare(sql).unwrap();
    let columns = statement.column_count();
    let rows = statement
        .query_map([], |row| {
            (0..columns)
                .map(|index| {
                    row.get::<_, SqlValue>(index)
                        .map(|value| format!("{value:?}"))
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .unwrap();

    json!(rows.map(Result::unwrap).collect::<Vec<_>>())
}
