use markhor_contract::adapter::TurnRequest;
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use markhor_contract::chat_settings::Subagents;
use markhor_contract::ids::{ConversationId, NativeSessionId, RunId};

pub fn request(text: &str) -> TurnRequest {
    TurnRequest {
        run_id: RunId::new_v7(),
        conversation_id: ConversationId::new_v7(),
        cwd: "/".to_owned(),
        text: text.to_owned(),
        images: Vec::new(),
        model: None,
        native_session_id: NativeSessionId("session-1".to_owned()),
        resume: false,
        references: Vec::new(),
        subagents: Subagents::Off,
        controls: TurnControls {
            permission_mode: PermissionMode::Ask,
            plan: PlanMode::Off,
            effort: None,
            options: Default::default(),
        },
        keep_warm: false,
        cut: None,
        spawn: Default::default(),
    }
}
