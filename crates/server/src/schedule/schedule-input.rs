use markhor_contract::schedule_plan::{Schedule, ScheduleTarget};
use markhor_contract::schedule_task::{CreateScheduleTask, UpdateScheduleTask};
use rusqlite::{Connection, OptionalExtension};

use crate::adapter_select::Adapters;
use crate::conversation::acp::acp_choice;
use crate::conversation::controls::valid_effort;
use crate::conversation::existing::require_enabled;
use crate::conversation::settings::valid_model_name;
use crate::op_error::OpError;
use crate::project::defaults::chat_acp_agent;
use crate::project::row::live_project;
use crate::schedule::time::{check_schedule, next_due, parse_zone};

const MAX_NAME_CHARS: usize = 80;
const MAX_PROMPT_CHARS: usize = 20_000;
pub const MAX_CATCH_UP_MINUTES: u32 = 1_440;

/* what a person may edit, before checks */
#[derive(Debug, Clone)]
pub struct TaskFields {
    pub name: String,
    pub prompt: String,
    pub schedule: Schedule,
    pub time_zone: String,
    pub target: ScheduleTarget,
    pub catch_up_minutes: u32,
    pub limit_guard_percent: u32,
}

impl From<&CreateScheduleTask> for TaskFields {
    fn from(body: &CreateScheduleTask) -> Self {
        Self {
            name: body.name.clone(),
            prompt: body.prompt.clone(),
            schedule: body.schedule.clone(),
            time_zone: body.time_zone.clone(),
            target: body.target.clone(),
            catch_up_minutes: body.catch_up_minutes,
            limit_guard_percent: body.limit_guard_percent,
        }
    }
}

impl From<&UpdateScheduleTask> for TaskFields {
    fn from(body: &UpdateScheduleTask) -> Self {
        Self {
            name: body.name.clone(),
            prompt: body.prompt.clone(),
            schedule: body.schedule.clone(),
            time_zone: body.time_zone.clone(),
            target: body.target.clone(),
            catch_up_minutes: body.catch_up_minutes,
            limit_guard_percent: body.limit_guard_percent,
        }
    }
}

fn clean_name(name: &str) -> Result<String, OpError> {
    let name = name.trim();

    if name.is_empty() || name.chars().count() > MAX_NAME_CHARS {
        return Err(OpError::invalid(format!(
            "a task name is 1 to {MAX_NAME_CHARS} characters"
        )));
    }

    if name.chars().any(char::is_control) {
        return Err(OpError::invalid("a task name has no control characters"));
    }

    Ok(name.to_owned())
}

fn clean_prompt(prompt: &str) -> Result<String, OpError> {
    if prompt.trim().is_empty() || prompt.chars().count() > MAX_PROMPT_CHARS {
        return Err(OpError::invalid(format!(
            "a prompt is 1 to {MAX_PROMPT_CHARS} characters"
        )));
    }

    if prompt.contains('\0') {
        return Err(OpError::invalid("a prompt has no NUL characters"));
    }

    Ok(prompt.to_owned())
}

pub fn clean_schedule(schedule: Schedule) -> Schedule {
    match schedule {
        Schedule::AtTime { time, mut weekdays } => {
            weekdays.sort_unstable();
            weekdays.dedup();

            Schedule::AtTime { time, weekdays }
        }
        other => other,
    }
}

fn live_chat(conn: &Connection, target: &ScheduleTarget) -> Result<(), OpError> {
    let ScheduleTarget::Chat { conversation_id } = target else {
        return Ok(());
    };
    let archived: Option<Option<String>> = conn
        .query_row(
            "SELECT archived_at FROM conversations WHERE conversation_id = ?1",
            [conversation_id.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    match archived {
        Some(None) => Ok(()),
        _ => Err(OpError::not_found("that chat is gone")),
    }
}

fn clean_target(
    conn: &Connection,
    adapters: &Adapters,
    target: ScheduleTarget,
) -> Result<ScheduleTarget, OpError> {
    live_chat(conn, &target)?;

    let ScheduleTarget::NewChat {
        project_id,
        harness,
        acp_agent,
        model,
        effort,
        ..
    } = &target
    else {
        return Ok(target);
    };

    let project = live_project(conn, *project_id)?;
    let resolved = harness.unwrap_or(project.default_harness);
    let agent = chat_acp_agent(acp_agent.as_ref(), resolved, &project);

    acp_choice(resolved, agent.as_ref(), adapters)?;

    if let Some(harness) = harness {
        require_enabled(adapters.get(*harness).is_some(), *harness)?;
    }

    model.as_deref().map(valid_model_name).transpose()?;
    effort.as_deref().map(valid_effort).transpose()?;

    Ok(target)
}

pub struct Checked {
    pub fields: TaskFields,
    pub zone_name: String,
}

/* a once time must still be ahead */
pub fn check_fields(
    conn: &Connection,
    adapters: &Adapters,
    fields: TaskFields,
    now: i64,
) -> Result<Checked, OpError> {
    let zone = parse_zone(&fields.time_zone)?;
    let schedule = clean_schedule(fields.schedule);

    check_schedule(&schedule, &zone)?;

    if fields.catch_up_minutes > MAX_CATCH_UP_MINUTES {
        return Err(OpError::invalid("catch-up is 0 to 1440 minutes"));
    }

    if !(1..=100).contains(&fields.limit_guard_percent) {
        return Err(OpError::invalid("the limit guard is 1 to 100 percent"));
    }

    if next_due(&schedule, &zone, now, now)?.is_none() {
        return Err(OpError::invalid("that time has already passed"));
    }

    Ok(Checked {
        zone_name: fields.time_zone.clone(),
        fields: TaskFields {
            name: clean_name(&fields.name)?,
            prompt: clean_prompt(&fields.prompt)?,
            schedule,
            target: clean_target(conn, adapters, fields.target)?,
            ..fields
        },
    })
}
