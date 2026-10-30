use markhor_contract::ids::AccountId;

use crate::account::chat_counts::{chat_counts, chats_using};
use crate::store::handle::Store;

const WORK: &str = "01920000-0000-7000-8000-0000000000a1";
const PERSONAL: &str = "01920000-0000-7000-8000-0000000000a2";

async fn switched_chat() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.sqlite3"))
        .await
        .unwrap();

    store
        .write(|tx| {
            tx.execute(
                "INSERT INTO conversations (conversation_id, title, cwd, default_model,
                     native_session_id, last_activity_at, harness, account_id)
                 VALUES ('chat', 't', '/tmp', 'default', 'x', 'now', 'claude', ?1)",
                [PERSONAL],
            )?;
            tx.execute(
                "INSERT INTO chat_sessions (conversation_id, harness, account_id, native_session_id)
                 VALUES ('chat', 'claude', ?1, 'kept')",
                [WORK],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    (dir, store)
}

fn work() -> AccountId {
    AccountId(WORK.parse().unwrap())
}

#[tokio::test]
async fn a_chat_that_switched_away_still_counts_for_the_account_holding_its_session() {
    let (_dir, store) = switched_chat().await;
    let used = store.read(|c| chats_using(c, work())).await.unwrap();

    assert_eq!(used, 1);
}

#[tokio::test]
async fn the_card_counts_match_the_removal_check_and_count_a_chat_once() {
    let (_dir, store) = switched_chat().await;
    let counts = store.read(|c| chat_counts(c)).await.unwrap();

    assert_eq!(counts.get(&work()), Some(&1));
    assert_eq!(counts.get(&AccountId(PERSONAL.parse().unwrap())), Some(&1));
}
