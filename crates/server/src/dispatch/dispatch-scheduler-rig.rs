use std::sync::Arc;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::chat_settings::Subagents;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{CommandId, ConversationId};
use rusqlite::params;
use serde_json::json;

use super::*;
use crate::agent_cli::config::AgentCliConfig;
use crate::command::submit::accept;
use crate::conversation::create::Stored;
use crate::conversation::new_chat::{NewChat, insert};

pub async fn rig() -> (tempfile::TempDir, Arc<Dispatcher>) {
    let root = tempfile::tempdir().unwrap();

    let store = Store::open(&root.path().join("markhor.sqlite3"))
        .await
        .unwrap();

    let adapter = FakeAdapter::new(Barriers::new());

    for _ in 0..8 {
        adapter.push_script(Script::new().session().hang());
    }

    let adapters = Arc::new(Adapters::new(vec![(Harness::Fake, adapter)]).unwrap());
    let scheduler = Arc::new(Notify::new());

    let mcp = crate::mcp::sessions::McpSessions::default();
    let warm = WarmChats::load(store.clone(), adapters.clone(), mcp.clone())
        .await
        .unwrap();

    let folder_locks = FolderLocks::new(scheduler.clone());
    let checkpoints = Checkpoints::open(root.path(), store.clone(), folder_locks.clone()).unwrap();
    let config = AgentCliConfig::from_process();

    let agent_cli = AgentCli::new(
        config.clone(),
        store.clone(),
        adapters.clone(),
        warm.clone(),
        scheduler.clone(),
    );

    let accounts = Accounts::new(&store, root.path(), &config, &warm);

    let context = Arc::new(Dispatcher {
        store,
        adapters,
        scheduler,
        warm,
        agent_cli,
        accounts,
        folder_locks,
        checkpoints,
        active_runs: Arc::new(ActiveRuns::default()),
        barriers: Barriers::new(),
        schedule_wake: Default::default(),
        recovering: Arc::new(Recovering::default()),
        attachments: AttachmentDir::open(root.path()).unwrap(),
        mcp,
        search_index: Default::default(),
        commands: Default::default(),
    });

    (root, context)
}

pub async fn queued(ctx: &Dispatcher, root: &std::path::Path) -> ConversationId {
    let chat = ConversationId::new_v7();
    let cwd = root.join(chat.to_string());

    std::fs::create_dir(&cwd).unwrap();

    let stored = Stored {
        title: "scheduler".into(),
        cwd: cwd.display().to_string(),
        default_model: "default".into(),
        harness: Harness::Fake,
        project_id: None,
        worktree_id: None,
        subagents: Subagents::On,
        acp_agent: None,
        account_id: None,
    };

    let body = serde_json::from_value(json!({ "conversation_id": chat })).unwrap();

    let command = serde_json::from_value(json!({
        "command_id": CommandId::new_v7(), "kind": "queue_next", "text": "hello",
    }))
    .unwrap();

    let meta = ctx.store.meta();
    let adapters = ctx.adapters.clone();

    ctx.store
        .write(move |tx| {
            insert(
                tx,
                meta,
                &NewChat::from(&body),
                &stored,
                "2026-10-29T00:00:00Z",
            )?;
            accept(tx, meta, &adapters, chat, &command)?;

            Ok(())
        })
        .await
        .unwrap();

    chat
}

pub async fn group(ctx: &Dispatcher, chats: Vec<ConversationId>, name: &str) {
    let name = name.to_owned();

    ctx.store
        .write(move |tx| {
            tx.execute(
                "INSERT INTO chat_groups (group_id, fingerprint, title, placement, created_at)
                 VALUES (?1, 'f', 'compare', 'in_folder', 'now')",
                [&name],
            )?;

            for (position, chat) in chats.into_iter().enumerate() {
                tx.execute(
                    "INSERT INTO chat_group_members (group_id, position, conversation_id,
                     command_id, label, harness, state)
                     SELECT ?1, ?2, conversation_id, command_id, 'fake', 'fake', 'started'
                     FROM command_states WHERE conversation_id = ?3",
                    params![name, position, chat.to_string()],
                )?;
            }

            Ok(())
        })
        .await
        .unwrap();
}

pub async fn status(ctx: &Dispatcher, chat: ConversationId) -> String {
    ctx.store
        .read(move |conn| {
            Ok(conn.query_row(
                "SELECT status FROM command_states WHERE conversation_id = ?1",
                [chat.to_string()],
                |row| row.get(0),
            )?)
        })
        .await
        .unwrap()
}

pub async fn grouped_pair(
    ctx: &Dispatcher,
    root: &std::path::Path,
) -> (ConversationId, ConversationId) {
    queued(ctx, root).await;
    queued(ctx, root).await;

    let ready = ctx
        .store
        .read(|conn| ready_conversations(conn))
        .await
        .unwrap();

    let (first, second) = (ready[0].id, ready[1].id);

    group(ctx, vec![first, second], "compare").await;

    (first, second)
}
