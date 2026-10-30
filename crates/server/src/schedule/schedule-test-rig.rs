use std::sync::Arc;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::harness::Harness;
use markhor_contract::ids::{ConversationId, ScheduleTaskId};
use markhor_contract::schedule_plan::{Schedule, ScheduleTarget};
use markhor_contract::schedule_task::CreateScheduleTask;
use rusqlite::params;

use crate::adapter_select::Adapters;
use crate::store::handle::Store;

pub const NOW: i64 = 1_800_000_000;

pub async fn rig() -> (tempfile::TempDir, Store, Arc<Adapters>, ConversationId) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.sqlite3"))
        .await
        .unwrap();
    let chat = ConversationId::new_v7();
    let adapter = FakeAdapter::new(Barriers::new());
    let adapters = Adapters::new(vec![(Harness::Fake, adapter)]).unwrap();

    store
        .write(move |tx| {
            tx.execute(
                "INSERT INTO conversations (conversation_id, title, cwd, default_model,
                     native_session_id, last_activity_at, harness)
                 VALUES (?1, 'chat', '/tmp', 'default', 'x', 'now', 'fake')",
                params![chat.to_string()],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    (dir, store, Arc::new(adapters), chat)
}

pub fn body(chat: ConversationId, enabled: bool) -> CreateScheduleTask {
    CreateScheduleTask {
        task_id: ScheduleTaskId::new_v7(),
        name: "Nightly".to_owned(),
        prompt: "go".to_owned(),
        schedule: Schedule::Every { minutes: 15 },
        time_zone: "UTC".to_owned(),
        target: ScheduleTarget::Chat {
            conversation_id: chat,
        },
        enabled,
        catch_up_minutes: 60,
        limit_guard_percent: 95,
    }
}
