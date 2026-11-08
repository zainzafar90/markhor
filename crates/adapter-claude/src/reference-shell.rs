use markhor_contract::adapter::{AdapterError, TurnRequest};
use markhor_contract::agent_controls::{PermissionMode, PlanMode};

/* shell commands run unasked, so references could be written */
pub fn refuse_unguarded_shell(request: &TurnRequest) -> Result<(), AdapterError> {
    let controls = &request.controls;
    let unasked = controls.plan == PlanMode::Off
        && matches!(
            controls.permission_mode,
            PermissionMode::Auto | PermissionMode::FullAccess
        );

    if request.references.is_empty() || !unasked {
        return Ok(());
    }

    Err(AdapterError::InvalidRequest(
        "Claude cannot keep reference folders read-only in this mode, so this chat did not run. Use Ask or Auto-accept edits, or remove the project's reference folders.".to_owned(),
    ))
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
    fn references_refuse_the_modes_that_run_shell_unasked() {
        for mode in [PermissionMode::Auto, PermissionMode::FullAccess] {
            let refused = refuse_unguarded_shell(&request(mode, PlanMode::Off, 1));

            assert!(
                matches!(refused, Err(AdapterError::InvalidRequest(_))),
                "{mode:?}"
            );
        }
    }

    #[test]
    fn gated_modes_plan_and_no_references_run_as_before() {
        let gated = [
            (PermissionMode::Ask, PlanMode::Off, 1),
            (PermissionMode::AutoAcceptEdits, PlanMode::Off, 1),
            (PermissionMode::FullAccess, PlanMode::On, 1),
            (PermissionMode::FullAccess, PlanMode::Off, 0),
            (PermissionMode::Auto, PlanMode::Off, 0),
        ];

        for (mode, plan, count) in gated {
            let result = refuse_unguarded_shell(&request(mode, plan, count));

            assert!(result.is_ok(), "{mode:?} {plan:?} {count}");
        }
    }
}
