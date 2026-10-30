use markhor_contract::event::RunEndStatus;

/* the stored text only picks a class and is never shown */
fn error_class(error: &str) -> &'static str {
    let text = error.to_lowercase();

    if text.contains("timed out") || text.contains("timeout") {
        return "Timed out";
    }

    if text.contains("exited") || text.contains("exit code") || text.contains("crash") {
        return "Agent exited";
    }

    "Agent error"
}

fn end_reason_label(end_reason: &str) -> Option<&'static str> {
    match end_reason {
        "rate_limit" => Some("Rate limited"),
        "usage_limit" => Some("Usage limit reached"),
        "overloaded" => Some("Service busy"),
        "signed_out" => Some("Signed out"),
        "context_full" => Some("Context full"),
        "aborted" => Some("Stopped"),
        _ => None,
    }
}

/* none for a completed run */
pub fn reason_label(
    status: RunEndStatus,
    error: Option<&str>,
    end_reason: Option<&str>,
) -> Option<&'static str> {
    match status {
        RunEndStatus::Completed => None,
        RunEndStatus::Interrupted => Some("Stopped"),
        RunEndStatus::Failed => end_reason
            .and_then(end_reason_label)
            .or_else(|| Some(error_class(error.unwrap_or_default()))),
    }
}

#[cfg(test)]
#[path = "conversation-reason-label-tests.rs"]
mod tests;
