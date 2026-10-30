use markhor_contract::agent_controls::PermissionMode;
use markhor_contract::chat_settings::ChatSettings;

/* None: nothing differs from the agent's own start */
pub fn settings_from_picks(
    model: Option<String>,
    effort: Option<String>,
    mode: Option<PermissionMode>,
) -> Option<ChatSettings> {
    if model.is_none() && effort.is_none() && mode.is_none() {
        return None;
    }

    Some(ChatSettings {
        subagents: None,
        default_model: model,
        permission_mode: mode,
        plan: None,
        effort,
        expected_settings_revision: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_picks_means_no_settings() {
        assert_eq!(settings_from_picks(None, None, None), None);
    }

    #[test]
    fn any_pick_makes_settings_with_the_rest_untouched() {
        let settings =
            settings_from_picks(Some("m".to_owned()), None, Some(PermissionMode::Ask)).unwrap();

        assert_eq!(settings.default_model.as_deref(), Some("m"));
        assert_eq!(settings.permission_mode, Some(PermissionMode::Ask));
        assert!(settings.effort.is_none() && settings.plan.is_none());
        assert!(settings.subagents.is_none() && settings.expected_settings_revision.is_none());
    }
}
