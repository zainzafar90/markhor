use markhor_contract::adapter::AdapterError;
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use serde_json::{Value, json};

use crate::reference::rule;

const PLAN_AGENT: &str = "plan";
const BUILD_AGENT: &str = "build";

/* auto needs a reviewer OpenCode lacks */
pub fn validate_controls(controls: &TurnControls) -> Result<(), AdapterError> {
    match controls.permission_mode {
        PermissionMode::Auto => Err(AdapterError::InvalidRequest(
            "opencode has no auto mode".to_owned(),
        )),
        _ => Ok(()),
    }
}

/* 2.x checks shell, 1.x checks bash */
fn ask_shell() -> [Value; 2] {
    [rule("shell", "*", "ask"), rule("bash", "*", "ask")]
}

fn rules_for(mode: PermissionMode) -> Vec<Value> {
    match mode {
        PermissionMode::Ask => [vec![rule("edit", "*", "ask")], ask_shell().to_vec()].concat(),
        PermissionMode::AutoAcceptEdits => {
            [vec![rule("edit", "*", "allow")], ask_shell().to_vec()].concat()
        }
        PermissionMode::FullAccess => vec![rule("*", "*", "allow")],
        PermissionMode::Auto => Vec::new(),
    }
}

/* session rules beat the plan agent's denials */
pub fn mode_rules(controls: &TurnControls) -> Vec<Value> {
    match controls.plan {
        PlanMode::On => Vec::new(),
        PlanMode::Off => rules_for(controls.permission_mode),
    }
}

/* switching modes drops the old mode's rules */
pub fn retired_mode_rules(controls: &TurnControls) -> Vec<Value> {
    let current = mode_rules(controls);

    PermissionMode::ALL
        .into_iter()
        .flat_map(rules_for)
        .filter(|rule| !current.contains(rule))
        .collect()
}

/* None: the session already runs the right agent */
pub fn agent_switch(plan: PlanMode, current: Option<&str>) -> Option<&'static str> {
    let planning = current == Some(PLAN_AGENT);

    match plan {
        PlanMode::On if !planning => Some(PLAN_AGENT),
        PlanMode::Off if planning => Some(BUILD_AGENT),
        _ => None,
    }
}

/* OpenCode's effort is the model's variant */
pub fn with_variant(mut model: Value, effort: Option<&str>) -> Value {
    if let Some(effort) = effort {
        model["variant"] = json!(effort);
    }

    model
}

#[cfg(test)]
mod tests {
    use super::*;

    fn controls(mode: PermissionMode, plan: PlanMode) -> TurnControls {
        TurnControls {
            permission_mode: mode,
            plan,
            effort: None,
            options: Default::default(),
        }
    }

    #[test]
    fn every_mode_maps_to_its_rules_and_retires_the_others() {
        let ask = rules_for(PermissionMode::Ask);
        let edits = rules_for(PermissionMode::AutoAcceptEdits);
        let full = vec![rule("*", "*", "allow")];
        let cases = [
            (PermissionMode::Ask, PlanMode::Off, ask.clone()),
            (
                PermissionMode::AutoAcceptEdits,
                PlanMode::Off,
                edits.clone(),
            ),
            (PermissionMode::FullAccess, PlanMode::Off, full.clone()),
            (PermissionMode::FullAccess, PlanMode::On, Vec::new()),
        ];

        assert_eq!(
            ask,
            [
                rule("edit", "*", "ask"),
                rule("shell", "*", "ask"),
                rule("bash", "*", "ask")
            ]
        );
        assert_eq!(
            edits,
            [
                rule("edit", "*", "allow"),
                rule("shell", "*", "ask"),
                rule("bash", "*", "ask")
            ]
        );

        for (mode, plan, rules) in cases {
            let controls = controls(mode, plan);
            let retired = retired_mode_rules(&controls);

            assert_eq!(mode_rules(&controls), rules, "{mode:?} {plan:?}");
            assert!(rules.iter().all(|rule| !retired.contains(rule)));
            assert!(
                [&ask, &edits, &full]
                    .into_iter()
                    .flatten()
                    .all(|rule| rules.contains(rule) || retired.contains(rule))
            );
        }
    }

    #[test]
    fn auto_is_rejected_not_ignored() {
        let auto = validate_controls(&controls(PermissionMode::Auto, PlanMode::Off));

        assert!(matches!(auto, Err(AdapterError::InvalidRequest(_))));

        for mode in [
            PermissionMode::Ask,
            PermissionMode::AutoAcceptEdits,
            PermissionMode::FullAccess,
        ] {
            assert!(validate_controls(&controls(mode, PlanMode::On)).is_ok());
        }
    }

    #[test]
    fn plan_switches_the_agent_only_when_it_differs() {
        let cases = [
            (PlanMode::On, None, Some("plan")),
            (PlanMode::On, Some("build"), Some("plan")),
            (PlanMode::On, Some("plan"), None),
            (PlanMode::Off, Some("plan"), Some("build")),
            (PlanMode::Off, Some("build"), None),
            (PlanMode::Off, Some("review"), None),
            (PlanMode::Off, None, None),
        ];

        for (plan, current, switch) in cases {
            assert_eq!(agent_switch(plan, current), switch, "{plan:?} {current:?}");
        }
    }

    #[test]
    fn effort_rides_on_the_model_as_its_variant() {
        let model = json!({ "providerID": "openai", "id": "gpt-5.5" });

        assert_eq!(
            with_variant(model.clone(), Some("high")),
            json!({ "providerID": "openai", "id": "gpt-5.5", "variant": "high" })
        );
        assert_eq!(with_variant(model.clone(), None), model);
    }
}
