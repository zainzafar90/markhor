use markhor_contract::adapter::AdapterError;
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};

/* pi runs every tool unasked */
pub fn validate_controls(controls: &TurnControls) -> Result<(), AdapterError> {
    let invalid = |reason: &str| Err(AdapterError::InvalidRequest(reason.to_owned()));

    if controls.permission_mode != PermissionMode::FullAccess {
        return invalid("pi has no approval modes");
    }

    if controls.plan == PlanMode::On {
        return invalid("pi has no plan mode");
    }

    let bad_effort = controls
        .effort
        .as_deref()
        .is_some_and(|effort| effort.is_empty() || effort.starts_with('-'));

    if bad_effort {
        return invalid("effort level is not valid");
    }

    Ok(())
}

pub fn control_args(controls: &TurnControls) -> Vec<String> {
    match &controls.effort {
        Some(effort) => vec!["--thinking".to_owned(), effort.clone()],
        None => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn controls(mode: PermissionMode, plan: PlanMode, effort: Option<&str>) -> TurnControls {
        TurnControls {
            permission_mode: mode,
            plan,
            effort: effort.map(str::to_owned),
            options: Default::default(),
        }
    }

    #[test]
    fn only_full_access_without_plan_is_a_pi_turn() {
        let cases = [
            (PermissionMode::Ask, PlanMode::Off, None, false),
            (PermissionMode::AutoAcceptEdits, PlanMode::Off, None, false),
            (PermissionMode::Auto, PlanMode::Off, None, false),
            (PermissionMode::FullAccess, PlanMode::On, None, false),
            (
                PermissionMode::FullAccess,
                PlanMode::Off,
                Some("--model"),
                false,
            ),
            (PermissionMode::FullAccess, PlanMode::Off, Some(""), false),
            (PermissionMode::FullAccess, PlanMode::Off, None, true),
            (PermissionMode::FullAccess, PlanMode::Off, Some("max"), true),
        ];

        for (mode, plan, effort, valid) in cases {
            let checked = validate_controls(&controls(mode, plan, effort));

            assert_eq!(checked.is_ok(), valid, "{mode:?} {plan:?} {effort:?}");
            assert!(checked.is_ok() || matches!(checked, Err(AdapterError::InvalidRequest(_))));
        }
    }

    #[test]
    fn effort_becomes_pis_thinking_level() {
        let high = controls(PermissionMode::FullAccess, PlanMode::Off, Some("high"));
        let none = controls(PermissionMode::FullAccess, PlanMode::Off, None);

        assert_eq!(control_args(&high), ["--thinking", "high"]);
        assert!(control_args(&none).is_empty());
    }
}
