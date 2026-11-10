use serde::{Deserialize, Serialize};

use crate::ids::{EnvironmentId, RunId, ScheduleTaskId};
use crate::schedule_plan::{Schedule, ScheduleTarget};
use crate::schedule_run::ScheduleRunView;

pub const DEFAULT_CATCH_UP_MINUTES: u32 = 60;
pub const DEFAULT_LIMIT_GUARD_PERCENT: u32 = 95;
pub const MAX_ENABLED_TASKS: u32 = 20;
pub const MAX_RUNS_PER_DAY: u32 = 48;
pub const MAX_RUNS_KEPT: u32 = 1_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScheduleCreator {
    Person,
    Agent,
}

fn default_catch_up() -> u32 {
    DEFAULT_CATCH_UP_MINUTES
}

fn default_limit_guard() -> u32 {
    DEFAULT_LIMIT_GUARD_PERCENT
}

/* task_id is the client's; the same body replays */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateScheduleTask {
    pub task_id: ScheduleTaskId,
    pub name: String,
    pub prompt: String,
    pub schedule: Schedule,
    pub time_zone: String,
    pub target: ScheduleTarget,
    pub enabled: bool,
    #[serde(default = "default_catch_up")]
    pub catch_up_minutes: u32,
    #[serde(default = "default_limit_guard")]
    pub limit_guard_percent: u32,
}

/* every editable field; a stale version is refused */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateScheduleTask {
    pub expected_version: u64,
    pub name: String,
    pub prompt: String,
    pub schedule: Schedule,
    pub time_zone: String,
    pub target: ScheduleTarget,
    pub catch_up_minutes: u32,
    pub limit_guard_percent: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetScheduleEnabled {
    pub expected_version: u64,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleTaskView {
    pub task_id: ScheduleTaskId,
    pub name: String,
    pub prompt: String,
    pub schedule: Schedule,
    pub time_zone: String,
    pub target: ScheduleTarget,
    pub enabled: bool,
    pub created_by: ScheduleCreator,
    pub version: u64,
    pub next_due_at: Option<String>,
    /* why a task stopped itself */
    pub paused_reason: Option<String>,
    pub catch_up_minutes: u32,
    pub limit_guard_percent: u32,
    /* set only on a limit-recovery resume */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moved_on_seq: Option<i64>,
    pub created_at: String,
    pub last_run: Option<ScheduleRunView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleTaskList {
    pub environment_id: EnvironmentId,
    pub tasks: Vec<ScheduleTaskView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleTaskReply {
    pub environment_id: EnvironmentId,
    pub replayed: bool,
    pub task: ScheduleTaskView,
}

/* an ended usage_limit turn with a known reset */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResumeOffer {
    pub run_id: RunId,
    pub resets_at: String,
    /* a resume already waits for this turn */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub armed: Option<ArmedResume>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArmedResume {
    pub task_id: ScheduleTaskId,
    pub resumes_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResumeOfferReply {
    pub environment_id: EnvironmentId,
    pub offer: Option<ResumeOffer>,
}

/* run must still be the chat's last */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResumeAtReset {
    pub task_id: ScheduleTaskId,
    pub run_id: RunId,
}
