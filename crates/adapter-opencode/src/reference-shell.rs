use markhor_contract::adapter::{AdapterError, TurnRequest};
use markhor_contract::agent_controls::{PermissionMode, PlanMode};

/* full access allows shell without asking */
pub fn validate_references(request: &TurnRequest) -> Result<(), AdapterError> {
    let controls = &request.controls;
    let unasked =
        controls.plan == PlanMode::Off && controls.permission_mode == PermissionMode::FullAccess;

    match request.references.is_empty() || !unasked {
        true => Ok(()),
        false => Err(AdapterError::InvalidRequest(
            "OpenCode cannot keep reference folders read-only in Full access, so this chat did not run. Use Ask or Auto-accept edits, or remove the project's reference folders.".to_owned(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use markhor_contract::agent_controls::TurnControls;
    use markhor_contract::chat_settings::Subagents;
    use markhor_contract::ids::{ConversationId, NativeSessionId, RunId};
    use markhor_contract::project::ReferenceDir;

    use super::*;

    fn request(mode: PermissionMode, plan: PlanMode, references: usize) -> TurnRequest {
        TurnRequest {
            run_id: RunId::new_v7(),
            conversation_id: ConversationId::new_v7(),
            cwd: "/tmp".to_owned(),
            text: "hi".to_owned(),
            images: Vec::new(),
            model: None,
            native_session_id: NativeSessionId("s".to_owned()),
            resume: false,
            references: (0..references)
                .map(|index| ReferenceDir {
                    path: format!("/refs/{index}"),
                    hint: None,
                })
                .collect(),
            subagents: Subagents::On,
            controls: TurnControls {
                permission_mode: mode,
                plan,
                effort: None,
            },
            keep_warm: false,
            cut: None,
            spawn: Default::default(),
        }
    }

    #[test]
    fn full_access_refuses_references_it_cannot_keep_read_only() {
        let refused = validate_references(&request(PermissionMode::FullAccess, PlanMode::Off, 1));

        assert!(matches!(refused, Err(AdapterError::InvalidRequest(_))));
    }

    #[test]
    fn gated_modes_plan_and_no_references_run_as_before() {
        let allowed = [
            (PermissionMode::Ask, PlanMode::Off, 1),
            (PermissionMode::AutoAcceptEdits, PlanMode::Off, 1),
            (PermissionMode::FullAccess, PlanMode::On, 1),
            (PermissionMode::FullAccess, PlanMode::Off, 0),
        ];

        for (mode, plan, count) in allowed {
            let result = validate_references(&request(mode, plan, count));

            assert!(result.is_ok(), "{mode:?} {plan:?} {count}");
        }
    }
}
