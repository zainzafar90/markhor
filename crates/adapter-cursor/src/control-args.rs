use markhor_contract::adapter::AdapterError;
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};

/* print mode cannot answer approvals */
pub fn validate_controls(controls: &TurnControls) -> Result<(), AdapterError> {
    let invalid = |reason: &str| Err(AdapterError::InvalidRequest(reason.to_owned()));

    if controls.permission_mode != PermissionMode::FullAccess {
        return invalid("cursor-agent has no approval modes");
    }

    if controls.effort.is_some() {
        return invalid("cursor-agent has no effort level; pick a thinking model");
    }

    Ok(())
}

/* plan: no --force; --trust instead (--force implies it) */
pub fn mode_args(plan: PlanMode) -> &'static [&'static str] {
    match plan {
        PlanMode::On => &["--mode", "plan", "--trust"],
        PlanMode::Off => &["--force"],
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
    fn only_full_access_without_effort_is_a_cursor_turn() {
        for plan in [PlanMode::Off, PlanMode::On] {
            let ok = controls(PermissionMode::FullAccess, plan, None);

            assert!(validate_controls(&ok).is_ok());
        }

        for bad in [
            controls(PermissionMode::Ask, PlanMode::Off, None),
            controls(PermissionMode::AutoAcceptEdits, PlanMode::Off, None),
            controls(PermissionMode::Auto, PlanMode::Off, None),
            controls(PermissionMode::Ask, PlanMode::On, None),
            controls(PermissionMode::FullAccess, PlanMode::Off, Some("high")),
        ] {
            assert!(validate_controls(&bad).is_err(), "{bad:?}");
        }
    }
}
