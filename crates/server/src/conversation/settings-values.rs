use markhor_contract::agent_controls::{PermissionMode, PlanMode};
use markhor_contract::agent_options::{AgentOptions, AgentOptionsChange};
use markhor_contract::chat_settings::{ChatSettings, Subagents};
use markhor_contract::event::{CreatedFacts, Event, EventEnvelope};
use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, OptionalExtension, params};

use crate::conversation::controls::{DEFAULT_EFFORT, agent_controls, valid_effort};
use crate::conversation::settings::valid_model_name;
use crate::conversation::settings_options::{merged_options, options_conflict};
use crate::op_error::OpError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingValues {
    pub subagents: Subagents,
    pub default_model: String,
    pub permission_mode: PermissionMode,
    pub plan: PlanMode,
    pub effort: String,
    pub agent_options: AgentOptions,
}

/* a body with every field validated */
pub struct Requested {
    subagents: Option<Subagents>,
    default_model: Option<String>,
    permission_mode: Option<PermissionMode>,
    plan: Option<PlanMode>,
    effort: Option<String>,
    /* None options stay unchanged */
    options: AgentOptions,
}

pub fn requested(body: &ChatSettings) -> Result<Requested, OpError> {
    let nothing = body.subagents.is_none()
        && body.default_model.is_none()
        && body.permission_mode.is_none()
        && body.plan.is_none()
        && body.effort.is_none();

    if nothing {
        return Err(OpError::invalid("settings body changes nothing"));
    }

    Ok(Requested {
        subagents: body.subagents,
        default_model: body
            .default_model
            .as_deref()
            .map(valid_model_name)
            .transpose()?,
        permission_mode: body.permission_mode,
        plan: body.plan,
        effort: body.effort.as_deref().map(valid_effort).transpose()?,
        options: AgentOptions::default(),
    })
}

pub fn requested_options(change: &AgentOptionsChange) -> Result<Requested, OpError> {
    let options = AgentOptions {
        fast_mode: change.fast_mode,
        thinking: change.thinking,
    };

    if options.is_default() {
        return Err(OpError::invalid("agent options body changes nothing"));
    }

    Ok(Requested {
        subagents: None,
        default_model: None,
        permission_mode: None,
        plan: None,
        effort: None,
        options,
    })
}

pub fn merged(current: &SettingValues, wanted: &Requested) -> SettingValues {
    SettingValues {
        subagents: wanted.subagents.unwrap_or(current.subagents),
        default_model: wanted
            .default_model
            .clone()
            .unwrap_or_else(|| current.default_model.clone()),
        permission_mode: wanted.permission_mode.unwrap_or(current.permission_mode),
        plan: wanted.plan.unwrap_or(current.plan),
        effort: wanted
            .effort
            .clone()
            .unwrap_or_else(|| current.effort.clone()),
        agent_options: merged_options(current.agent_options, wanted.options),
    }
}

/* only a field changed by both sides conflicts */
pub fn conflicting(then: &SettingValues, current: &SettingValues, next: &SettingValues) -> bool {
    let both = |changed_here: bool, changed_there: bool| changed_here && changed_there;

    both(
        next.subagents != current.subagents,
        then.subagents != current.subagents,
    ) || both(
        next.default_model != current.default_model,
        then.default_model != current.default_model,
    ) || both(
        next.permission_mode != current.permission_mode,
        then.permission_mode != current.permission_mode,
    ) || both(next.plan != current.plan, then.plan != current.plan)
        || both(next.effort != current.effort, then.effort != current.effort)
        || options_conflict(
            then.agent_options,
            current.agent_options,
            next.agent_options,
        )
}

/* None: that revision is not this chat's */
pub fn values_at(
    conn: &Connection,
    id: ConversationId,
    revision: u64,
) -> Result<Option<SettingValues>, OpError> {
    let kind = match revision {
        0 => "conversation.created",
        _ => "conversation.settings_changed",
    };

    let envelope: Option<String> = conn
        .query_row(
            "SELECT envelope FROM journal WHERE conversation_id = ?1 AND type = ?2
                 AND (?3 = 0 OR seq = ?3) ORDER BY seq LIMIT 1",
            params![id.to_string(), kind, i64::try_from(revision).unwrap_or(-1)],
            |row| row.get(0),
        )
        .optional()?;

    let Some(envelope) = envelope else {
        return Ok(None);
    };

    let parsed: EventEnvelope = serde_json::from_str(&envelope)
        .map_err(|error| OpError::Persistence(format!("journal event does not parse: {error}")))?;

    Ok(match parsed.event {
        Event::ConversationCreated(CreatedFacts {
            subagents,
            default_model,
            harness,
            ..
        }) => Some(SettingValues {
            subagents,
            default_model,
            permission_mode: agent_controls(harness).native_mode,
            plan: PlanMode::Off,
            effort: DEFAULT_EFFORT.to_owned(),
            agent_options: AgentOptions::default(),
        }),
        Event::ConversationSettingsChanged {
            subagents,
            default_model,
            permission_mode,
            plan,
            effort,
            agent_options,
        } => Some(SettingValues {
            subagents,
            default_model,
            permission_mode,
            plan,
            effort,
            agent_options,
        }),
        _ => None,
    })
}

#[cfg(test)]
#[path = "settings-values-tests.rs"]
mod tests;
