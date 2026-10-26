use zenro_contract::agent_controls::PermissionMode;
use zenro_contract::chat_group::GroupPlacement;
use zenro_contract::chat_settings::ChatSettings;
use zenro_contract::harness::Harness;

use crate::conversation::controls::{agent_controls, valid_effort};
use crate::conversation::settings::valid_model_name;
use crate::op_error::OpError;

const ONE_FOLDER: &str =
    "same_folder works only while this chat and the child both ask before acting";

/* the parent's mode is the ceiling; a child never starts above it */
pub fn child_mode(harness: Harness, parent: PermissionMode) -> Result<PermissionMode, OpError> {
    let controls = agent_controls(harness);

    if controls.native_mode.rank() <= parent.rank() {
        return Ok(controls.native_mode);
    }

    controls
        .modes
        .iter()
        .copied()
        .filter(|mode| mode.rank() <= parent.rank())
        .max_by_key(|mode| mode.rank())
        .ok_or_else(|| {
            OpError::invalid(format!(
                "{} has no mode at or below this chat's {}; pick another agent",
                harness.as_str(),
                parent.as_str()
            ))
        })
}

/* None: nothing differs from the agent's own start */
pub fn child_settings(
    harness: Harness,
    parent: PermissionMode,
    model: Option<&str>,
    effort: Option<&str>,
    placement: GroupPlacement,
) -> Result<Option<ChatSettings>, OpError> {
    let mode = child_mode(harness, parent)?;

    if placement == GroupPlacement::InFolder
        && (parent != PermissionMode::Ask || mode != PermissionMode::Ask)
    {
        return Err(OpError::invalid(ONE_FOLDER));
    }

    let model = model.map(valid_model_name).transpose()?;
    let effort = effort.map(valid_effort).transpose()?;
    let lowered = (mode != agent_controls(harness).native_mode).then_some(mode);

    if model.is_none() && effort.is_none() && lowered.is_none() {
        return Ok(None);
    }

    Ok(Some(ChatSettings {
        subagents: None,
        default_model: model,
        permission_mode: lowered,
        plan: None,
        effort,
        expected_settings_revision: None,
    }))
}

#[cfg(test)]
#[path = "mcp-child-mode-tests.rs"]
mod tests;
