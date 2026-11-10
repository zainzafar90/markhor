use markhor_contract::agent_controls::PlanMode;
use markhor_contract::chat_settings::ChatSettingsReply;

use crate::chat::chat_demo_settings::{permission_kind, shown_id};
use crate::ffi::ffi_records_settings::ChatSettingsView;

pub fn apply_reply(settings: &mut ChatSettingsView, reply: ChatSettingsReply) {
    settings.revision = reply.settings_revision;
    settings.effort = reply.effort;
    settings.plan = reply.plan == PlanMode::On;
    settings.permission = permission_kind(reply.permission_mode);

    if settings.model != reply.default_model {
        settings.model_label = shown_id(settings.agent, &reply.default_model);
        settings.model = reply.default_model;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chat::chat_demo_settings::unknown_settings;
    use crate::ffi::ffi_records_settings::PermissionKind;

    #[test]
    fn a_reply_replaces_model_permission_and_revision() {
        let reply: ChatSettingsReply = serde_json::from_value(serde_json::json!({
            "environment_id": "01920000-0000-7000-8000-000000000001",
            "replayed": false,
            "conversation_id": "01920000-0000-7000-8000-000000000002",
            "subagents": "off",
            "default_model": "opus",
            "permission_mode": "full_access",
            "plan": "on",
            "effort": "high",
            "settings_revision": 9,
            "uncached_reread": false
        }))
        .unwrap();
        let mut settings = unknown_settings();

        apply_reply(&mut settings, reply);

        assert_eq!(settings.model, "opus");
        assert_eq!(settings.permission, PermissionKind::FullAccess);
        assert_eq!(settings.revision, 9);
        assert!(settings.plan);
    }
}
