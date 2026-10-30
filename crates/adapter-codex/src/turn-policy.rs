use markhor_contract::adapter::AdapterError;
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use serde_json::{Value, json};

/* plan needs experimentalApi, which we keep off */
pub fn validate_controls(controls: &TurnControls) -> Result<(), AdapterError> {
    match controls.plan {
        PlanMode::On => Err(AdapterError::InvalidRequest(
            "codex has no plan mode".to_owned(),
        )),
        PlanMode::Off => Ok(()),
    }
}

/* turn/start keeps these for later turns too */
pub fn apply_controls(params: &mut Value, controls: &TurnControls) {
    let (approval, sandbox, reviewer) = match controls.permission_mode {
        PermissionMode::Ask => ("untrusted", "readOnly", "user"),
        PermissionMode::AutoAcceptEdits => ("on-request", "workspaceWrite", "user"),
        PermissionMode::Auto => ("on-request", "workspaceWrite", "auto_review"),
        PermissionMode::FullAccess => ("never", "dangerFullAccess", "user"),
    };

    params["approvalPolicy"] = json!(approval);
    params["sandboxPolicy"] = json!({ "type": sandbox });
    params["approvalsReviewer"] = json!(reviewer);

    if let Some(effort) = &controls.effort {
        params["effort"] = json!(effort);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn applied(mode: PermissionMode, effort: Option<&str>) -> Value {
        let mut params = json!({ "threadId": "t" });
        let controls = TurnControls {
            permission_mode: mode,
            plan: PlanMode::Off,
            effort: effort.map(str::to_owned),
        };

        apply_controls(&mut params, &controls);

        params
    }

    #[test]
    fn every_permission_mode_maps_to_a_codex_policy_triple() {
        let cases = [
            (PermissionMode::Ask, "untrusted", "readOnly", "user"),
            (
                PermissionMode::AutoAcceptEdits,
                "on-request",
                "workspaceWrite",
                "user",
            ),
            (
                PermissionMode::Auto,
                "on-request",
                "workspaceWrite",
                "auto_review",
            ),
            (
                PermissionMode::FullAccess,
                "never",
                "dangerFullAccess",
                "user",
            ),
        ];

        for (mode, approval, sandbox, reviewer) in cases {
            assert_eq!(
                applied(mode, None),
                json!({
                    "threadId": "t",
                    "approvalPolicy": approval,
                    "sandboxPolicy": { "type": sandbox },
                    "approvalsReviewer": reviewer,
                }),
                "{mode:?}"
            );
        }
    }

    #[test]
    fn effort_is_sent_only_when_chosen() {
        assert_eq!(applied(PermissionMode::Ask, Some("high"))["effort"], "high");
        assert!(applied(PermissionMode::Ask, None).get("effort").is_none());
    }

    #[test]
    fn plan_mode_is_rejected_not_ignored() {
        let mut controls = TurnControls {
            permission_mode: PermissionMode::Ask,
            plan: PlanMode::On,
            effort: None,
        };

        assert!(matches!(
            validate_controls(&controls),
            Err(AdapterError::InvalidRequest(_))
        ));

        controls.plan = PlanMode::Off;

        assert!(validate_controls(&controls).is_ok());
    }
}
