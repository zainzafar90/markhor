use markhor_contract::adapter::AdapterError;
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};

pub fn validate_controls(controls: &TurnControls) -> Result<(), AdapterError> {
    let bad_effort = controls
        .effort
        .as_deref()
        .is_some_and(|effort| effort.is_empty() || effort.starts_with('-'));

    if bad_effort {
        return Err(AdapterError::InvalidRequest(
            "effort level is not valid".to_owned(),
        ));
    }

    Ok(())
}

pub fn control_args(controls: &TurnControls) -> Vec<String> {
    let mut args = vec!["--permission-mode".to_owned()];

    match (controls.plan, controls.permission_mode) {
        (PlanMode::On, _) => args.push("plan".to_owned()),
        /* 2.1.310 hides it but still accepts it */
        (PlanMode::Off, PermissionMode::Ask) => args.push("default".to_owned()),
        (PlanMode::Off, PermissionMode::AutoAcceptEdits) => args.push("acceptEdits".to_owned()),
        (PlanMode::Off, PermissionMode::Auto) => args.push("auto".to_owned()),
        (PlanMode::Off, PermissionMode::FullAccess) => {
            args.push("bypassPermissions".to_owned());
            args.push("--allow-dangerously-skip-permissions".to_owned());
        }
    }

    if let Some(effort) = &controls.effort {
        args.push("--effort".to_owned());
        args.push(effort.clone());
    }

    args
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
    fn every_control_maps_to_its_native_claude_flags() {
        let cases: [(TurnControls, &[&str]); 7] = [
            (
                controls(PermissionMode::Ask, PlanMode::Off, None),
                &["--permission-mode", "default"],
            ),
            (
                controls(PermissionMode::AutoAcceptEdits, PlanMode::Off, None),
                &["--permission-mode", "acceptEdits"],
            ),
            (
                controls(PermissionMode::Auto, PlanMode::Off, None),
                &["--permission-mode", "auto"],
            ),
            (
                controls(PermissionMode::FullAccess, PlanMode::Off, None),
                &[
                    "--permission-mode",
                    "bypassPermissions",
                    "--allow-dangerously-skip-permissions",
                ],
            ),
            (
                controls(PermissionMode::Ask, PlanMode::On, None),
                &["--permission-mode", "plan"],
            ),
            (
                controls(PermissionMode::FullAccess, PlanMode::On, None),
                &["--permission-mode", "plan"],
            ),
            (
                controls(PermissionMode::Auto, PlanMode::Off, Some("xhigh")),
                &["--permission-mode", "auto", "--effort", "xhigh"],
            ),
        ];

        for (controls, expected) in cases {
            assert_eq!(control_args(&controls), expected, "{controls:?}");
        }
    }

    #[test]
    fn an_effort_that_reads_as_a_flag_is_rejected() {
        let flag = controls(PermissionMode::Ask, PlanMode::Off, Some("--model"));
        let empty = controls(PermissionMode::Ask, PlanMode::Off, Some(""));
        let level = controls(PermissionMode::Ask, PlanMode::Off, Some("max"));

        assert!(matches!(
            validate_controls(&flag),
            Err(AdapterError::InvalidRequest(_))
        ));

        assert!(validate_controls(&empty).is_err());
        assert!(validate_controls(&level).is_ok());
    }
}
