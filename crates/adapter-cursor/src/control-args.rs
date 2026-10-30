use markhor_contract::adapter::AdapterError;
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};

/* print mode declines what needs approval; it never asks */
pub fn validate_controls(controls: &TurnControls) -> Result<(), AdapterError> {
    let invalid = |reason: &str| Err(AdapterError::InvalidRequest(reason.to_owned()));

    if controls.permission_mode != PermissionMode::FullAccess {
        return invalid("cursor-agent has no approval modes");
    }

    if controls.plan == PlanMode::On {
        return invalid("cursor-agent has no plan mode");
    }

    if controls.effort.is_some() {
        return invalid("cursor-agent has no effort level; pick a thinking model");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn controls(mode: PermissionMode, plan: PlanMode, effort: Option<&str>) -> TurnControls {
        TurnControls {
            permission_mode: mode,
            plan,
            effort: effort.map(str::to_owned),
        }
    }

    #[test]
    fn only_full_access_without_plan_or_effort_is_a_cursor_turn() {
        let ok = controls(PermissionMode::FullAccess, PlanMode::Off, None);

        assert!(validate_controls(&ok).is_ok());

        for bad in [
            controls(PermissionMode::Ask, PlanMode::Off, None),
            controls(PermissionMode::AutoAcceptEdits, PlanMode::Off, None),
            controls(PermissionMode::Auto, PlanMode::Off, None),
            controls(PermissionMode::FullAccess, PlanMode::On, None),
            controls(PermissionMode::FullAccess, PlanMode::Off, Some("high")),
        ] {
            assert!(validate_controls(&bad).is_err(), "{bad:?}");
        }
    }
}
