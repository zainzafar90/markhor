use std::path::Path;

use serde_json::Value;
use zenro_contract::adapter::TurnRequest;

use crate::extension::GUARD_COMMAND;
use crate::wire::text_at;

/* --session-id silently creates a missing session */
pub fn check_session(request: &TurnRequest, state: &Value) -> Result<(), String> {
    let asked = &request.native_session_id.0;
    let opened = text_at(state, "/sessionId");

    if opened != asked {
        return Err(format!("pi opened session {opened:?}, expected {asked}"));
    }

    let file = text_at(state, "/sessionFile");
    let saved = !file.is_empty() && Path::new(file).is_file();

    if request.resume && !saved {
        return Err(format!(
            "pi has no saved session {asked}; resuming would lose the earlier context"
        ));
    }

    Ok(())
}

/* the guard extension registers this command */
pub fn guard_loaded(commands: &Value) -> bool {
    commands
        .get("commands")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .any(|command| {
            text_at(command, "/name") == GUARD_COMMAND && text_at(command, "/source") == "extension"
        })
}

pub fn state_model(state: &Value) -> String {
    let provider = text_at(state, "/model/provider");
    let id = text_at(state, "/model/id");

    if provider.is_empty() || id.is_empty() {
        return id.to_owned();
    }

    format!("{provider}/{id}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use zenro_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
    use zenro_contract::chat_settings::Subagents;
    use zenro_contract::ids::{NativeSessionId, RunId};

    fn request(resume: bool) -> TurnRequest {
        TurnRequest {
            run_id: RunId::new_v7(),
            conversation_id: zenro_contract::ids::ConversationId::new_v7(),
            keep_warm: false,
            cwd: "/".into(),
            text: "hi".into(),
            images: Vec::new(),
            model: None,
            native_session_id: NativeSessionId("s1".into()),
            resume,
            references: Vec::new(),
            subagents: Subagents::Off,
            controls: TurnControls {
                permission_mode: PermissionMode::FullAccess,
                plan: PlanMode::Off,
                effort: None,
            },
        }
    }

    #[test]
    fn a_foreign_session_or_a_lost_resume_is_refused() {
        let fresh = json!({ "sessionId": "s1", "sessionFile": "/nonexistent/s1.jsonl" });
        let foreign = json!({ "sessionId": "s2" });

        assert!(check_session(&request(false), &fresh).is_ok());
        assert!(check_session(&request(true), &fresh).is_err());
        assert!(check_session(&request(false), &foreign).is_err());
    }

    #[test]
    fn the_model_names_its_provider_when_known() {
        let full = json!({ "model": { "provider": "openai", "id": "gpt-5" } });
        let bare = json!({ "model": { "id": "local" } });

        assert_eq!(state_model(&full), "openai/gpt-5");
        assert_eq!(state_model(&bare), "local");
        assert_eq!(state_model(&json!({})), "");
    }

    #[test]
    fn only_our_extension_command_proves_the_guard() {
        let ours = json!({ "commands": [{ "name": GUARD_COMMAND, "source": "extension" }] });
        let prompt = json!({ "commands": [{ "name": GUARD_COMMAND, "source": "prompt" }] });

        assert!(guard_loaded(&ours));
        assert!(!guard_loaded(&prompt));
        assert!(!guard_loaded(&json!({ "commands": [] })));
    }
}
