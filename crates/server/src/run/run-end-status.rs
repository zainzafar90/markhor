use markhor_contract::event::RunEndStatus;

pub fn end_status_text(status: RunEndStatus) -> &'static str {
    match status {
        RunEndStatus::Completed => "completed",
        RunEndStatus::Failed => "failed",
        RunEndStatus::Interrupted => "interrupted",
    }
}
