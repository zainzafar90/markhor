use markhor_contract::adapter::TurnRequest;
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use markhor_contract::chat_settings::Subagents;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{ConversationId, NativeSessionId, RunId};

use super::*;

fn request() -> TurnRequest {
    TurnRequest {
        run_id: RunId::new_v7(),
        conversation_id: ConversationId::new_v7(),
        cwd: "/work".into(),
        text: "hi".into(),
        images: Vec::new(),
        model: None,
        native_session_id: NativeSessionId("s".into()),
        resume: true,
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
        spawn: Default::default(),
    }
}

fn entry(fingerprint: WarmFingerprint) -> WarmEntry {
    WarmEntry {
        fingerprint,
        parked_at: std::time::Instant::now(),
        generation: 1,
        process: None,
    }
}

#[test]
fn turning_agent_tools_on_never_reuses_an_agent_parked_without_a_token() {
    use markhor_contract::agent_mcp::{McpAttach, McpToken};

    let base = request();
    let warm = entry(WarmFingerprint::of(Harness::Claude, &base));
    let mut tools = base.clone();

    tools.spawn.mcp = Some(McpAttach {
        url: "http://127.0.0.1:1/mcp".into(),
        token: McpToken::new("zmcp_x".into()),
        read_only_tools: Vec::new(),
        own_mcp: false,
    });

    let next = WarmFingerprint::of(Harness::Claude, &tools);

    assert!(!can_reuse(Some(&warm), &next, true));
}
