#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ScheduleRow {
    pub task_id: String,
    pub name: String,
    pub enabled: bool,
    pub version: u64,
    pub next_due_at: Option<String>,
    pub paused_reason: Option<String>,
    pub last_result: Option<String>,
}
