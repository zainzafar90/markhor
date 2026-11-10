use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use serde_json::{Value, json};

/* fresh thread without plan names no mode */
pub fn collaboration_mode(
    controls: &TurnControls,
    holds_mode: bool,
    model: &str,
    default_effort: Option<&str>,
) -> Option<Value> {
    let mode = match controls.plan {
        PlanMode::On => "plan",
        PlanMode::Off => "default",
    };
    let effort = controls.effort.as_deref().or(default_effort);

    holds_mode.then(|| {
        json!({
            "mode": mode,
            "settings": {
                "model": model,
                "reasoning_effort": effort,
                "developer_instructions": null,
            },
        })
    })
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
            options: Default::default(),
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

    fn controls(plan: PlanMode, effort: Option<&str>) -> TurnControls {
        TurnControls {
            permission_mode: PermissionMode::Ask,
            plan,
            effort: effort.map(str::to_owned),
            options: Default::default(),
        }
    }

    #[test]
    fn plan_on_names_the_plan_collaboration_mode() {
        let mode = collaboration_mode(&controls(PlanMode::On, None), true, "gpt-5", Some("low"));

        assert_eq!(
            mode,
            Some(json!({
                "mode": "plan",
                "settings": {
                    "model": "gpt-5",
                    "reasoning_effort": "low",
                    "developer_instructions": null,
                },
            }))
        );
    }

    #[test]
    fn an_experimental_process_returns_to_default_when_plan_is_off() {
        let mode = collaboration_mode(&controls(PlanMode::Off, Some("high")), true, "m", None);

        assert_eq!(
            mode.as_ref().map(|mode| &mode["mode"]),
            Some(&json!("default"))
        );
        assert_eq!(
            mode.map(|mode| mode["settings"]["reasoning_effort"].clone()),
            Some(json!("high"))
        );
    }

    #[test]
    fn a_plain_process_never_sends_a_mode() {
        assert!(collaboration_mode(&controls(PlanMode::Off, None), false, "m", None).is_none());
    }
}
