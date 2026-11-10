use markhor_contract::adapter::{AdapterNote, TurnRequest};
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use markhor_contract::agent_mcp::TurnSpawn;
use markhor_contract::chat_settings::Subagents;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{ConversationId, NativeSessionId, RunId};
use markhor_contract::project_env::ProjectEnv;
use tokio::sync::Notify;

use super::start_turn;
use crate::account::service::Accounts;
use crate::adapter_select::Adapters;
use crate::agent_cli::state::AgentCli;
use crate::attachment::files::AttachmentDir;
use crate::checkpoint::Checkpoints;
use crate::dispatch::active_runs::ActiveRuns;
use crate::dispatch::folder_locks::FolderLocks;
use crate::dispatch::recovering::Recovering;
use crate::dispatch::scheduler::Dispatcher;
use crate::queue::ready::ready_conversations;
use crate::store::handle::Store;
use crate::warm::chats::WarmChats;

#[allow(dead_code, clippy::duplicate_mod)]
#[path = "dispatch-scheduler-rig.rs"]
mod rig;

const SECRET: &str = "ghp_fake0123456789";

fn request(conversation_id: ConversationId, cwd: &std::path::Path) -> TurnRequest {
    let spawn = TurnSpawn {
        env: ProjectEnv::new(vec![("TOKEN".into(), SECRET.into())], vec![SECRET.into()]),
        ..Default::default()
    };

    TurnRequest {
        run_id: RunId::new_v7(),
        conversation_id,
        cwd: cwd.display().to_string(),
        text: "hi".into(),
        images: Vec::new(),
        model: None,
        native_session_id: NativeSessionId("s".into()),
        resume: false,
        references: Vec::new(),
        subagents: Subagents::On,
        controls: TurnControls {
            permission_mode: PermissionMode::Ask,
            plan: PlanMode::Off,
            effort: None,
            options: Default::default(),
        },
        keep_warm: true,
        cut: None,
        spawn,
    }
}

#[tokio::test]
async fn a_parked_note_before_the_pump_is_masked() {
    let (root, ctx) = rig::rig().await;
    let chat = ConversationId::new_v7();
    let started = start_turn(&ctx, Harness::Fake, request(chat, root.path())).await;

    assert!(started.is_ok());

    let note = ctx.store.parked_masks().mask(AdapterNote::ParkedReply {
        conversation_id: chat,
        text: format!("done {SECRET}"),
    });
    let shown = format!("{note:?}");

    assert!(!shown.contains("0123") && shown.contains("***"), "{shown}");
}
