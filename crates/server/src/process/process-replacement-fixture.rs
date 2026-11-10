use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use markhor_adapter_claude::{ClaudeAdapter, Timeouts};
use markhor_adapter_fake::Barriers;
use markhor_contract::chat_settings::Subagents;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{CommandId, ConversationId, RunId};
use serde_json::json;

use crate::account::service::Accounts;
use crate::adapter_select::Adapters;
use crate::agent_cli::config::AgentCliConfig;
use crate::agent_cli::state::AgentCli;
use crate::attachment::files::AttachmentDir;
use crate::checkpoint::Checkpoints;
use crate::command::submit::{SubmitContext, submit_command};
use crate::conversation::create::Stored;
use crate::conversation::new_chat::{NewChat, insert};
use crate::dispatch::active_runs::ActiveRuns;
use crate::dispatch::folder_locks::FolderLocks;
use crate::dispatch::recovering::Recovering;
use crate::dispatch::scheduler::Dispatcher;
use crate::process::record::OwnedProcess;
use crate::process::replacement::commit_replacement;
use crate::queue::claim::{Claim, claim_next};
use crate::store::handle::Store;
use crate::warm::chats::WarmChats;

pub struct Fixture {
    pub _root: tempfile::TempDir,
    pub context: Arc<Dispatcher>,
    pub claim: Claim,
    pub log: PathBuf,
}

pub async fn fixture(mode: &str) -> Fixture {
    let root = tempfile::tempdir().unwrap();
    let cwd = root.path().join("cwd");
    let log = root.path().join("log");
    let database = root.path().join("markhor.sqlite3");

    let fixtures =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../adapter-claude/tests/fixtures");

    std::fs::create_dir(&cwd).unwrap();
    std::fs::create_dir(&log).unwrap();

    std::fs::write(cwd.join("fake-claude.env"), format!(
        "FAKE_CLAUDE_LOG_DIR='{}'\nFAKE_CLAUDE_MODE='{mode}'\nFAKE_CLAUDE_FRAMES='{}'\nFAKE_CLAUDE_LOST='stderr'\nFAKE_CLAUDE_OWNER_DB='{}'\n",
        log.display(), fixtures.join("frames/text-turn.jsonl").display(), database.display(),
    )).unwrap();

    let store = Store::open(&database).await.unwrap();
    let recording = store.clone();

    let owner = Arc::new(move |run_id, process_group| {
        let store = recording.clone();
        let (sender, receiver) = tokio::sync::oneshot::channel();

        tokio::spawn(async move {
            let owned = OwnedProcess {
                run_id,
                process_group,
                start_marker: "fake-start".into(),
            };

            let result = commit_replacement(store, owned).await;

            let _ = sender.send(result);
        });

        receiver
    });

    let timeouts = Timeouts {
        interrupt_grace: Duration::from_millis(100),
        kill_grace: Duration::from_millis(100),
        ..Timeouts::default()
    };

    let adapter = ClaudeAdapter::new(Some(fixtures.join("fake-claude.sh")), timeouts)
        .with_config_root(root.path().join("config"))
        .with_process_owner(owner);

    let adapters = Arc::new(Adapters::new(vec![(Harness::Claude, Arc::new(adapter))]).unwrap());
    let conversation = ConversationId::new_v7();
    let body = serde_json::from_value(json!({ "conversation_id": conversation })).unwrap();

    let stored = Stored {
        title: "Replacement ownership".into(),
        cwd: cwd.display().to_string(),
        default_model: "default".into(),
        harness: Harness::Claude,
        project_id: None,
        worktree_id: None,
        subagents: Subagents::On,
        acp_agent: None,
        account_id: None,
    };

    let meta = store.meta();

    store
        .write(move |tx| {
            insert(
                tx,
                meta,
                &NewChat::from(&body),
                &stored,
                "2026-10-25T10:00:00Z",
            )?;

            tx.execute(
                "UPDATE conversations SET resume_session_id = native_session_id",
                [],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    let active_runs = Arc::new(ActiveRuns::default());
    let scheduler = Arc::new(tokio::sync::Notify::new());

    let submit = SubmitContext {
        store: store.clone(),
        adapters: adapters.clone(),
        active_runs: active_runs.clone(),
        scheduler: scheduler.clone(),
        folders: FolderLocks::new(scheduler.clone()),
    };

    let command = serde_json::from_value(json!({
        "command_id": CommandId::new_v7(), "kind": "queue_next", "text": "Say hello",
    }))
    .unwrap();

    submit_command(&submit, conversation, command)
        .await
        .unwrap();

    let claim = store
        .write(move |tx| claim_next(tx, conversation, RunId::new_v7(), &[]))
        .await
        .unwrap()
        .unwrap();

    let warm = WarmChats::load(store.clone(), adapters.clone(), Default::default())
        .await
        .unwrap();

    let folder_locks = FolderLocks::new(scheduler.clone());
    let checkpoints = Checkpoints::open(root.path(), store.clone(), folder_locks.clone()).unwrap();

    let agent_cli = AgentCli::new(
        AgentCliConfig::from_process(),
        store.clone(),
        adapters.clone(),
        warm.clone(),
        scheduler.clone(),
    );

    let accounts = Accounts::new(&store, root.path(), &AgentCliConfig::from_process(), &warm);

    let context = Arc::new(Dispatcher {
        store,
        adapters,
        active_runs,
        scheduler,
        warm,
        agent_cli,
        accounts,
        barriers: Barriers::new(),
        schedule_wake: Default::default(),
        recovering: Arc::new(Recovering::default()),
        folder_locks,
        attachments: AttachmentDir::open(root.path()).unwrap(),
        checkpoints,
        mcp: Default::default(),
        search_index: Default::default(),
        commands: Default::default(),
    });

    Fixture {
        _root: root,
        context,
        claim,
        log,
    }
}
