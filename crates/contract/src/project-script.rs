use serde::{Deserialize, Serialize};

use crate::ids::{ConversationId, EnvironmentId, ProjectId, ScriptRunId};

/* a script named setup runs on worktree create */
pub const SETUP_SCRIPT: &str = "setup";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectScript {
    pub name: String,
    pub command: String,
    pub timeout_secs: u32,
}

/* replaces the whole list */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetProjectScripts {
    pub scripts: Vec<ProjectScript>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectScripts {
    pub environment_id: EnvironmentId,
    pub project_id: ProjectId,
    pub scripts: Vec<ProjectScript>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScriptTrigger {
    Setup,
    Manual,
}

impl ScriptTrigger {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Setup => "setup",
            Self::Manual => "manual",
        }
    }
}

/* unknown: the server stopped mid-run */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScriptRunStatus {
    Running,
    Succeeded,
    Failed,
    TimedOut,
    Stopped,
    Unknown,
}

impl ScriptRunStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::TimedOut => "timed_out",
            Self::Stopped => "stopped",
            Self::Unknown => "unknown",
        }
    }
}

/* output keeps the tail; truncated says so */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScriptRun {
    pub run_id: ScriptRunId,
    pub conversation_id: ConversationId,
    pub name: String,
    pub command: String,
    pub trigger: ScriptTrigger,
    pub status: ScriptRunStatus,
    pub exit_code: Option<i32>,
    pub output: String,
    pub output_truncated: bool,
    pub started_at: String,
    pub ended_at: Option<String>,
}

/* the latest run of each script name */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScriptRunList {
    pub environment_id: EnvironmentId,
    pub runs: Vec<ScriptRun>,
}

/* run_id makes a retry replay */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartScriptRun {
    pub run_id: ScriptRunId,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScriptRunReply {
    pub environment_id: EnvironmentId,
    pub replayed: bool,
    pub run: ScriptRun,
}
