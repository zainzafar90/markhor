use markhor_contract::agent_controls::{PermissionMode, PlanMode};
use markhor_contract::chat_group::{
    CreateChatGroup, GroupPlacement, GroupTarget, MAX_GROUP_TARGETS, MIN_GROUP_TARGETS,
};
use markhor_contract::chat_settings::ChatSettings;
use markhor_contract::harness::Harness;
use std::collections::HashSet;

use crate::conversation::controls::{agent_controls, check_controls, valid_effort};
use crate::conversation::settings::valid_model_name;
use crate::conversation::settings_picks::settings_from_picks;
use crate::conversation::title::auto_title;
use crate::files::exact::hash_hex;
use crate::op_error::OpError;
use crate::share::read::agent_label;

const MAX_TITLE_CHARS: usize = 200;
const FALLBACK_TITLE: &str = "Compare";
const ONE_FOLDER: &str = "Several agents can't write one folder at once; pick a git project";

#[derive(Debug, Clone)]
pub struct PlannedTarget {
    pub target: GroupTarget,
    pub label: String,
    pub title: String,
    pub settings: Option<ChatSettings>,
}

#[derive(Debug, Clone)]
pub struct Plan {
    pub group_title: String,
    pub fingerprint: String,
    pub targets: Vec<PlannedTarget>,
}

/* every rule that needs no database */
pub fn plan_group(body: &CreateChatGroup) -> Result<Plan, OpError> {
    check_shape(body)?;

    let group_title = auto_title(&body.text).unwrap_or_else(|| FALLBACK_TITLE.to_owned());
    let labels = labels_of(&body.targets);
    let mut targets = Vec::with_capacity(body.targets.len());

    for (target, label) in body.targets.iter().zip(labels) {
        check_acp_shape(target)?;

        let settings = settings_of(target, body.placement)?;
        let title = format!("{group_title} · {label}")
            .chars()
            .take(MAX_TITLE_CHARS)
            .collect();

        targets.push(PlannedTarget {
            target: target.clone(),
            label,
            title,
            settings,
        });
    }

    Ok(Plan {
        group_title,
        fingerprint: fingerprint_of(body)?,
        targets,
    })
}

fn check_shape(body: &CreateChatGroup) -> Result<(), OpError> {
    let count = body.targets.len();

    if !(MIN_GROUP_TARGETS..=MAX_GROUP_TARGETS).contains(&count) {
        return Err(OpError::invalid(format!(
            "a group takes {MIN_GROUP_TARGETS} to {MAX_GROUP_TARGETS} targets, not {count}"
        )));
    }

    let chats: HashSet<_> = body.targets.iter().map(|t| t.conversation_id).collect();
    let commands: HashSet<_> = body.targets.iter().map(|t| t.command_id).collect();

    if chats.len() != count || commands.len() != count {
        return Err(OpError::invalid("a chat or command id is listed twice"));
    }

    if body.text.trim().is_empty() && body.attachments.is_empty() {
        return Err(OpError::invalid("write a prompt or add a file"));
    }

    if body.placement == GroupPlacement::Worktree && body.project_id.is_none() {
        return Err(OpError::invalid("worktrees need a git project"));
    }

    Ok(())
}

fn labels_of(targets: &[GroupTarget]) -> Vec<String> {
    let bases: Vec<String> = targets.iter().map(base_label).collect();
    let mut seen = std::collections::HashMap::new();

    bases
        .iter()
        .map(|base| {
            if bases.iter().filter(|other| *other == base).count() == 1 {
                return base.clone();
            }

            let number = seen.entry(base.clone()).or_insert(0);

            *number += 1;

            format!("{base} #{number}")
        })
        .collect()
}

fn check_acp_shape(target: &GroupTarget) -> Result<(), OpError> {
    match (target.harness, &target.acp_agent) {
        (Harness::Acp, None) => Err(OpError::invalid("an acp target needs acp_agent")),
        (Harness::Acp, Some(_)) | (_, None) => Ok(()),
        (_, Some(_)) => Err(OpError::invalid(
            "acp_agent only applies to the acp harness",
        )),
    }
}

fn base_label(target: &GroupTarget) -> String {
    let agent = match &target.acp_agent {
        Some(id) => id.to_string(),
        None => agent_label(target.harness).to_owned(),
    };

    match target.model.as_deref() {
        Some(model) if !model.is_empty() && model != "default" => format!("{agent} {model}"),
        _ => agent,
    }
}

fn settings_of(
    target: &GroupTarget,
    placement: GroupPlacement,
) -> Result<Option<ChatSettings>, OpError> {
    let native = agent_controls(target.harness).native_mode;
    let mode = target.permission_mode.unwrap_or(native);

    if mode.rank() > native.rank() {
        return Err(OpError::invalid(format!(
            "{} starts in {}; a group never raises a mode",
            agent_label(target.harness),
            native.as_str()
        )));
    }

    if placement == GroupPlacement::InFolder
        && (mode != PermissionMode::Ask
            || check_controls(target.harness, mode, PlanMode::Off).is_err())
    {
        return Err(OpError::invalid(ONE_FOLDER));
    }

    check_controls(target.harness, mode, PlanMode::Off)?;

    let model = target.model.as_deref().map(valid_model_name).transpose()?;
    let effort = target.effort.as_deref().map(valid_effort).transpose()?;

    /* an adopted chat keeps no earlier mode */
    Ok(settings_from_picks(model, effort, Some(mode)))
}

fn fingerprint_of(body: &CreateChatGroup) -> Result<String, OpError> {
    let bytes = serde_json::to_vec(body)?;

    Ok(hash_hex(&bytes))
}

#[cfg(test)]
#[path = "chat-group-plan-acp-tests.rs"]
mod acp_tests;
#[cfg(test)]
#[path = "chat-group-plan-rig.rs"]
mod rig;
#[cfg(test)]
#[path = "chat-group-plan-tests.rs"]
mod tests;
