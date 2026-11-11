use markhor_contract::ids::{ConversationId, NativeSessionId};
use rusqlite::{Connection, params};

use crate::handoff::apply::apply_switched;
use crate::handoff::start::project_run_started;
use crate::handoff::state::read_agent;
use crate::store::handle::Store;

const SESSION: &str = "shared-session";

fn chat(conn: &Connection, resume: Option<&str>) -> ConversationId {
    let id = ConversationId::new_v7();

    conn.execute(
        "INSERT INTO conversations (conversation_id, title, cwd, default_model,
             native_session_id, resume_session_id, last_activity_at, harness)
         VALUES (?1, 'chat', '/tmp', 'default', ?1, ?2, 'now', 'fake')",
        params![id.to_string(), resume],
    )
    .unwrap();

    id
}

fn owner(conn: &Connection) -> String {
    conn.query_row(
        "SELECT conversation_id FROM native_session_owners WHERE native_session_id = ?1",
        [SESSION],
        |row| row.get(0),
    )
    .unwrap()
}

fn switch_to_session(conn: &Connection, chat: ConversationId) {
    let mut switched = read_agent(conn, chat).unwrap().snapshot();

    switched.session.resume_session_id = Some(NativeSessionId(SESSION.to_owned()));
    apply_switched(conn, chat, &switched).unwrap();
}

async fn rig() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.sqlite3"))
        .await
        .unwrap();

    (dir, store)
}

#[tokio::test]
async fn a_rewind_onto_a_free_session_claims_it_and_a_rival_loses() {
    let (_dir, store) = rig().await;
    let (first, rival) = store
        .write(|tx| {
            let (first, rival) = (chat(tx, None), chat(tx, None));

            switch_to_session(tx, first);
            switch_to_session(tx, rival);

            Ok((first, rival))
        })
        .await
        .unwrap();
    let held = store.read(|conn| Ok(owner(conn))).await.unwrap();

    assert_eq!(held, first.to_string());
    assert_ne!(held, rival.to_string());
}

#[tokio::test]
async fn a_restart_start_claims_its_session_and_a_rival_start_loses() {
    let (_dir, store) = rig().await;
    let (first, rival) = store
        .write(|tx| {
            let (first, rival) = (chat(tx, None), chat(tx, None));
            let session = NativeSessionId(SESSION.to_owned());

            project_run_started(tx, first, &session).unwrap();
            project_run_started(tx, rival, &session).unwrap();

            Ok((first, rival))
        })
        .await
        .unwrap();
    let held = store.read(|conn| Ok(owner(conn))).await.unwrap();

    assert_eq!(held, first.to_string());
    assert_ne!(held, rival.to_string());
}
