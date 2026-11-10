/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/testkit/fixtures/pi_compaction/pi_transcript.ndjson (test shapes) */
use std::path::Path;

use markhor_contract::adapter::TurnRequest;
use serde_json::Value;

use crate::extension::GUARD_COMMAND;
use crate::wire::text_at;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opened {
    AsAsked,
    /* resume target never saved; pi opened it empty */
    Fresh,
}

/* --session-id silently creates a missing session */
pub fn check_session(request: &TurnRequest, state: &Value) -> Result<Opened, String> {
    let asked = &request.native_session_id.0;
    let opened = text_at(state, "/sessionId");

    if opened != asked {
        return Err(format!("pi opened session {opened:?}, expected {asked}"));
    }

    let file = text_at(state, "/sessionFile");
    let saved = !file.is_empty() && Path::new(file).is_file();

    if !request.resume || saved {
        return Ok(Opened::AsAsked);
    }

    match state.get("messageCount").and_then(Value::as_u64) {
        Some(0) => Ok(Opened::Fresh),
        _ => Err(format!(
            "pi has no saved session {asked} but reports earlier messages"
        )),
    }
}

/* an extension can move pi to another session */
pub fn switched_session(stats: &Value, ours: &str) -> bool {
    let reported = text_at(stats, "/sessionId");

    !reported.is_empty() && reported != ours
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

pub fn native_busy(state: &Value) -> Result<bool, String> {
    let streaming = state["isStreaming"].as_bool();
    let compacting = state["isCompacting"].as_bool();
    let pending = state["pendingMessageCount"].as_u64();

    match (streaming, compacting, pending) {
        (Some(streaming), Some(compacting), Some(pending)) => {
            Ok(streaming || compacting || pending > 0)
        }
        _ => Err("pi get_state returned an invalid activity state".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
    use markhor_contract::chat_settings::Subagents;
    use markhor_contract::ids::{NativeSessionId, RunId};
    use serde_json::json;

    fn request(resume: bool) -> TurnRequest {
        TurnRequest {
            run_id: RunId::new_v7(),
            conversation_id: markhor_contract::ids::ConversationId::new_v7(),
            keep_warm: false,
            cut: None,
            spawn: Default::default(),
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
                options: Default::default(),
            },
        }
    }

    #[test]
    fn a_lost_resume_starts_fresh_but_a_foreign_or_odd_session_is_refused() {
        let fresh = json!({ "sessionId": "s1", "sessionFile": "/nonexistent/s1.jsonl" });
        let empty = json!({ "sessionId": "s1", "sessionFile": "", "messageCount": 0 });
        let odd = json!({ "sessionId": "s1", "sessionFile": "", "messageCount": 4 });
        let foreign = json!({ "sessionId": "s2" });

        assert_eq!(check_session(&request(false), &fresh), Ok(Opened::AsAsked));
        assert_eq!(check_session(&request(true), &empty), Ok(Opened::Fresh));
        assert!(
            check_session(&request(true), &fresh).is_err(),
            "count unknown"
        );
        assert!(check_session(&request(true), &odd).is_err());
        assert!(check_session(&request(false), &foreign).is_err());
    }

    #[test]
    fn a_recorded_stats_session_id_is_ours_or_a_switch() {
        let stats = json!({ "sessionFile": "/pi-sessions/session-1.jsonl",
            "sessionId": "00000000-0000-4000-8000-000000000002", "userMessages": 1 });

        assert!(!switched_session(
            &stats,
            "00000000-0000-4000-8000-000000000002"
        ));
        assert!(switched_session(&stats, "s1"));
        assert!(!switched_session(&json!({ "userMessages": 1 }), "s1"));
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
    fn a_recorded_idle_state_is_not_busy_but_compacting_or_queued_is() {
        let state = |compacting: bool, pending: u64| json!({ "isStreaming": false, "isCompacting": compacting, "pendingMessageCount": pending });

        assert_eq!(native_busy(&state(false, 0)), Ok(false));
        assert_eq!(native_busy(&state(true, 0)), Ok(true));
        assert_eq!(native_busy(&state(false, 1)), Ok(true));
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
