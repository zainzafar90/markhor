use zenro_contract::adapter::TurnRequest;

/* Claude Code 2.1.310 resolves this to its default */
const DEFAULT_ALIAS: &str = "default";

/* set: Claude skips the transcript model restore */
const STARTUP_MODEL_ENV: &str = "ANTHROPIC_MODEL";

pub fn startup_model_set() -> bool {
    std::env::var_os(STARTUP_MODEL_ENV).is_some_and(|value| !value.is_empty())
}

/* resume restores the transcript's model unless overridden */
pub fn model_arg(request: &TurnRequest, startup_model: bool) -> Option<&str> {
    match &request.model {
        Some(model) => Some(model),
        None if request.resume && !startup_model => Some(DEFAULT_ALIAS),
        None => None,
    }
}

#[cfg(test)]
mod tests {
    use zenro_contract::chat_settings::Subagents;

    use super::*;

    fn request(resume: bool, model: Option<&str>) -> TurnRequest {
        TurnRequest {
            run_id: zenro_contract::ids::RunId::new_v7(),
            cwd: "/tmp".to_owned(),
            text: "hi".to_owned(),
            model: model.map(str::to_owned),
            native_session_id: zenro_contract::ids::NativeSessionId("s".to_owned()),
            resume,
            references: Vec::new(),
            subagents: Subagents::On,
        }
    }

    #[test]
    fn a_default_resume_asks_for_claudes_own_default_not_the_transcripts() {
        assert_eq!(model_arg(&request(true, None), false), Some("default"));
        assert_eq!(model_arg(&request(false, None), false), None);
        assert_eq!(model_arg(&request(true, Some("opus")), false), Some("opus"));
    }

    #[test]
    fn anthropic_model_already_beats_the_restore_so_nothing_is_added() {
        assert_eq!(model_arg(&request(true, None), true), None);
    }
}
