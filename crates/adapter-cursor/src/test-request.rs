use markhor_contract::adapter::TurnRequest;
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use markhor_contract::chat_settings::Subagents;
use markhor_contract::ids::{ConversationId, NativeSessionId, RunId};

pub fn request(resume: bool, model: Option<&str>, text: &str) -> TurnRequest {
    TurnRequest {
        run_id: RunId::new_v7(),
        conversation_id: ConversationId::new_v7(),
        cwd: std::env::temp_dir().display().to_string(),
        text: text.to_owned(),
        images: Vec::new(),
        model: model.map(str::to_owned),
        native_session_id: NativeSessionId("11111111-2222-3333-4444-555555555555".into()),
        resume,
        references: Vec::new(),
        subagents: Subagents::On,
        controls: TurnControls {
            permission_mode: PermissionMode::FullAccess,
            plan: PlanMode::Off,
            effort: None,
            options: Default::default(),
        },
        keep_warm: false,
        cut: None,
        spawn: Default::default(),
    }
}
