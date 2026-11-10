use markhor_contract::adapter::TurnRequest;

/* Claude Code 2.1.310 resolves this to its default */
const DEFAULT_ALIAS: &str = "default";

/* resume restores the transcript's model unless overridden */
pub fn model_arg(
    request: &TurnRequest,
    configured: impl FnOnce() -> Option<String>,
) -> Option<String> {
    match &request.model {
        Some(model) => Some(model.clone()),
        None if request.resume => Some(configured().unwrap_or_else(|| DEFAULT_ALIAS.to_owned())),
        None => None,
    }
}

#[cfg(test)]
mod tests {
    use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
    use markhor_contract::chat_settings::Subagents;

    use super::*;

    fn request(resume: bool, model: Option<&str>) -> TurnRequest {
        TurnRequest {
            run_id: markhor_contract::ids::RunId::new_v7(),
            conversation_id: markhor_contract::ids::ConversationId::new_v7(),
            keep_warm: false,
            cut: None,
            spawn: Default::default(),
            cwd: "/tmp".to_owned(),
            text: "hi".to_owned(),
            images: Vec::new(),
            model: model.map(str::to_owned),
            native_session_id: markhor_contract::ids::NativeSessionId("s".to_owned()),
            resume,
            references: Vec::new(),
            subagents: Subagents::On,
            controls: TurnControls {
                permission_mode: PermissionMode::Ask,
                plan: PlanMode::Off,
                effort: None,
                options: Default::default(),
            },
        }
    }

    fn arg(resume: bool, model: Option<&str>, configured: Option<&str>) -> Option<String> {
        model_arg(&request(resume, model), || configured.map(str::to_owned))
    }

    #[test]
    fn a_default_resume_without_configured_model_asks_for_claudes_default() {
        assert_eq!(arg(true, None, None).as_deref(), Some("default"));
        assert_eq!(arg(false, None, None), None);
        assert_eq!(arg(true, Some("opus"), None).as_deref(), Some("opus"));
    }

    #[test]
    fn a_default_resume_passes_the_configured_model_over_the_transcripts() {
        assert_eq!(arg(true, None, Some("haiku")).as_deref(), Some("haiku"));
        assert_eq!(arg(false, None, Some("haiku")), None);
        assert_eq!(
            arg(true, Some("opus"), Some("haiku")).as_deref(),
            Some("opus")
        );
    }
}
