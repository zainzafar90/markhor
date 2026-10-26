use sha2::{Digest, Sha256};
use std::collections::HashSet;
use zenro_contract::agent_controls::{PermissionMode, PlanMode};
use zenro_contract::chat_group::{
    CreateChatGroup, GroupPlacement, GroupTarget, MAX_GROUP_TARGETS, MIN_GROUP_TARGETS,
};
use zenro_contract::chat_settings::ChatSettings;
use zenro_contract::harness::Harness;

use crate::conversation::controls::{agent_controls, check_controls, valid_effort};
use crate::conversation::settings::valid_model_name;
use crate::conversation::title::auto_title;
use crate::op_error::OpError;

const MAX_TITLE_CHARS: usize = 200;
const FALLBACK_TITLE: &str = "Compare";
const ONE_FOLDER: &str = "Several agents can't write one folder at once; pick a git project";

#[derive(Debug, Clone)]
pub struct PlannedTarget {
    pub target: GroupTarget,
    pub label: String,
    pub title: String,
    /* None: nothing to change from the agent's start */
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

fn harness_name(harness: Harness) -> &'static str {
    match harness {
        Harness::Claude => "Claude Code",
        Harness::Codex => "Codex",
        Harness::Opencode => "OpenCode",
        Harness::Pi => "Pi",
        Harness::Fake => "Fake",
    }
}

/* two alike get #1 and #2 in request order */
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

fn base_label(target: &GroupTarget) -> String {
    match target.model.as_deref() {
        Some(model) if !model.is_empty() && model != "default" => {
            format!("{} {model}", harness_name(target.harness))
        }
        _ => harness_name(target.harness).to_owned(),
    }
}

fn rank(mode: PermissionMode) -> u8 {
    match mode {
        PermissionMode::Ask => 0,
        PermissionMode::AutoAcceptEdits => 1,
        PermissionMode::Auto => 2,
        PermissionMode::FullAccess => 3,
    }
}

fn settings_of(
    target: &GroupTarget,
    placement: GroupPlacement,
) -> Result<Option<ChatSettings>, OpError> {
    let native = agent_controls(target.harness).native_mode;
    let mode = target.permission_mode.unwrap_or(native);

    if rank(mode) > rank(native) {
        return Err(OpError::invalid(format!(
            "{} starts in {}; a group never raises a mode",
            harness_name(target.harness),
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
    let lowered = (mode != native).then_some(mode);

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

fn fingerprint_of(body: &CreateChatGroup) -> Result<String, OpError> {
    let bytes = serde_json::to_vec(body)?;

    Ok(Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

#[cfg(test)]
#[path = "fan-out-plan-rig.rs"]
mod rig;
#[cfg(test)]
#[path = "fan-out-plan-tests.rs"]
mod tests;
