use markhor_contract::agent_controls::{PermissionMode, PlanMode};
use markhor_contract::handoff::ControlSet;

use crate::conversation::controls::{DEFAULT_EFFORT, agent_controls};
use crate::handoff::key::AgentKey;
use crate::op_error::OpError;

pub struct Carried {
    pub controls: ControlSet,
    /* what changed, for the divider */
    pub note: Option<String>,
}

fn mode_label(mode: PermissionMode) -> &'static str {
    match mode {
        PermissionMode::Ask => "Ask",
        PermissionMode::AutoAcceptEdits => "Auto-accept edits",
        PermissionMode::Auto => "Auto",
        PermissionMode::FullAccess => "Full access",
    }
}

/* the first supported mode at or below the picked one */
fn step_down(mode: PermissionMode, supported: &[PermissionMode]) -> Option<PermissionMode> {
    PermissionMode::ALL
        .into_iter()
        .rev()
        .filter(|candidate| candidate.rank() <= mode.rank())
        .find(|candidate| supported.contains(candidate))
}

fn refusal(target: &AgentKey, supported: &[PermissionMode]) -> OpError {
    let modes: Vec<&str> = supported.iter().map(|mode| mode_label(*mode)).collect();

    OpError::invalid(format!(
        "{} cannot run in a mode as safe as the one picked; it only has: {}",
        target.label(),
        modes.join(", ")
    ))
}

/* never a less safe mode than the one picked; nothing steps up */
/* never a less safe mode */
pub fn carry(
    from: &ControlSet,
    target: &AgentKey,
    effort: Option<&str>,
    agent_changes: bool,
) -> Result<Carried, OpError> {
    let support = agent_controls(target.harness);
    let plan_lost = from.plan == PlanMode::On && !support.plan;

    let wanted = if plan_lost {
        PermissionMode::Ask
    } else {
        from.permission_mode
    };

    let mode = step_down(wanted, support.modes).ok_or_else(|| refusal(target, support.modes))?;

    let note = if plan_lost {
        Some(format!(
            "{} (no plan mode on {})",
            mode_label(mode),
            target.label()
        ))
    } else if mode != from.permission_mode {
        Some(format!(
            "{} (no {} mode on {})",
            mode_label(mode),
            mode_label(from.permission_mode),
            target.label()
        ))
    } else {
        None
    };

    let kept = if agent_changes {
        DEFAULT_EFFORT
    } else {
        from.effort.as_str()
    };

    Ok(Carried {
        controls: ControlSet {
            permission_mode: mode,
            plan: if plan_lost { PlanMode::Off } else { from.plan },
            effort: effort.unwrap_or(kept).to_owned(),
        },
        note,
    })
}

#[cfg(test)]
#[path = "handoff-controls-tests.rs"]
mod tests;
