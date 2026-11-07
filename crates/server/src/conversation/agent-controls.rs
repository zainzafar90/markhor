use markhor_contract::agent_controls::{PermissionMode, PlanMode};
use markhor_contract::harness::Harness;

use crate::op_error::OpError;
use PermissionMode::{Ask, AutoAcceptEdits, FullAccess};

/* the server passes no effort flag for this */
pub const DEFAULT_EFFORT: &str = "default";

const MAX_EFFORT_LEN: usize = 32;

/* native agent behavior; the web mirrors it */
pub struct AgentControls {
    pub modes: &'static [PermissionMode],
    pub native_mode: PermissionMode,
    pub plan: bool,
}

pub fn agent_controls(harness: Harness) -> AgentControls {
    match harness {
        Harness::Claude | Harness::Fake => AgentControls {
            modes: &PermissionMode::ALL,
            native_mode: Ask,
            plan: true,
        },
        Harness::Codex => AgentControls {
            modes: &PermissionMode::ALL,
            native_mode: AutoAcceptEdits,
            plan: true,
        },
        Harness::Opencode => AgentControls {
            modes: &[Ask, AutoAcceptEdits, FullAccess],
            native_mode: FullAccess,
            plan: true,
        },
        Harness::Pi => AgentControls {
            modes: &[FullAccess],
            native_mode: FullAccess,
            plan: false,
        },
        /* print mode cannot approve; plan is --mode plan */
        Harness::Cursor => AgentControls {
            modes: &[FullAccess],
            native_mode: FullAccess,
            plan: true,
        },
        Harness::Acp => AgentControls {
            modes: &[Ask, AutoAcceptEdits, FullAccess],
            native_mode: Ask,
            plan: false,
        },
    }
}

pub fn check_controls(
    harness: Harness,
    mode: PermissionMode,
    plan: PlanMode,
) -> Result<(), OpError> {
    let controls = agent_controls(harness);

    if !controls.modes.contains(&mode) {
        return Err(OpError::invalid(format!(
            "{} has no {} mode",
            harness.as_str(),
            mode.as_str()
        )));
    }

    if plan == PlanMode::On && !controls.plan {
        return Err(OpError::invalid(format!(
            "{} has no plan mode",
            harness.as_str()
        )));
    }

    Ok(())
}

/* an argv value: no leading dash */
pub fn valid_effort(effort: &str) -> Result<String, OpError> {
    let allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || "_-".contains(c);

    let valid = !effort.is_empty()
        && effort.len() <= MAX_EFFORT_LEN
        && !effort.starts_with('-')
        && effort.chars().all(allowed);

    if !valid {
        return Err(OpError::invalid(format!(
            "an effort must be 1 to {MAX_EFFORT_LEN} of a-z 0-9 _ -, not starting with -"
        )));
    }

    Ok(effort.to_owned())
}

pub fn effort_arg(stored: String) -> Option<String> {
    (stored != DEFAULT_EFFORT).then_some(stored)
}

pub fn parse_mode(text: &str) -> Result<PermissionMode, OpError> {
    PermissionMode::parse(text)
        .ok_or_else(|| OpError::Persistence(format!("stored permission mode {text} is unknown")))
}

pub fn parse_plan(text: &str) -> Result<PlanMode, OpError> {
    PlanMode::parse(text)
        .ok_or_else(|| OpError::Persistence(format!("stored plan {text} is unknown")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use PermissionMode::Auto;

    #[test]
    fn every_native_mode_is_one_its_agent_supports() {
        let all = [
            Harness::Claude,
            Harness::Codex,
            Harness::Opencode,
            Harness::Pi,
            Harness::Cursor,
            Harness::Acp,
            Harness::Fake,
        ];

        for harness in all {
            let controls = agent_controls(harness);

            assert!(
                controls.modes.contains(&controls.native_mode),
                "{harness:?}"
            );
        }
    }

    #[test]
    fn codex_starts_workspace_write_and_pi_can_only_run_freely() {
        assert_eq!(agent_controls(Harness::Codex).native_mode, AutoAcceptEdits);
        assert_eq!(agent_controls(Harness::Claude).native_mode, Ask);
        assert!(check_controls(Harness::Pi, Ask, PlanMode::Off).is_err());
        assert!(check_controls(Harness::Pi, FullAccess, PlanMode::Off).is_ok());
    }

    #[test]
    fn agents_without_a_native_mechanism_reject_it() {
        assert!(check_controls(Harness::Opencode, Auto, PlanMode::Off).is_err());
        assert!(check_controls(Harness::Codex, Ask, PlanMode::On).is_ok());
        assert!(check_controls(Harness::Acp, Ask, PlanMode::On).is_err());
        assert!(check_controls(Harness::Opencode, Ask, PlanMode::On).is_ok());
        assert!(check_controls(Harness::Claude, Auto, PlanMode::On).is_ok());
        assert!(check_controls(Harness::Cursor, FullAccess, PlanMode::On).is_ok());
        assert!(check_controls(Harness::Cursor, Ask, PlanMode::On).is_err());
    }

    #[test]
    fn efforts_are_argv_safe_words_and_default_means_no_flag() {
        assert!(valid_effort("xhigh").is_ok());

        for bad in ["", "-high", "High", "a b", &"x".repeat(33)] {
            assert!(valid_effort(bad).is_err(), "{bad}");
        }

        assert_eq!(effort_arg("default".to_owned()), None);
        assert_eq!(effort_arg("max".to_owned()).as_deref(), Some("max"));
    }
}
