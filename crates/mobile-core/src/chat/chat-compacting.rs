use markhor_contract::context_window::CompactTrigger;
use markhor_contract::event::Event;
use markhor_contract::run_end::NoticeKind;

use crate::chat::chat_project_bits::tokens;
use crate::chat::chat_wait::WaitState;

/* a boundary, run end or failed notice clears it */
pub fn next_compacting(state: Option<CompactTrigger>, event: &Event) -> Option<CompactTrigger> {
    match event {
        Event::RunCompacting { trigger } => Some(*trigger),
        Event::RunCompacted(_) | Event::RunEnded { .. } | Event::RunStarted { .. } => None,
        Event::RunNotice {
            kind: NoticeKind::CompactionFailed,
            ..
        } => None,
        _ => state,
    }
}

/* only a running turn shows it; queued stays queued */
pub fn with_compacting(wait: WaitState, compacting: bool) -> WaitState {
    match wait {
        WaitState::Word { turn } | WaitState::Thinking { turn, .. } if compacting => {
            WaitState::Compacting { turn }
        }
        other => other,
    }
}

/* the divider text; idle compactions say so */
pub fn compaction_label(
    before: Option<u64>,
    after: Option<u64>,
    trigger: Option<CompactTrigger>,
) -> String {
    let title = match trigger {
        Some(CompactTrigger::Idle) => "Context compacted before sending",
        _ => "Context compacted",
    };

    match (before, after) {
        (None, None) => title.to_owned(),
        _ => format!("{title}: {} to {} tokens", tokens(before), tokens(after)),
    }
}

/* muted, like the thinking form */
#[uniffi::export]
pub fn compacting_line(elapsed_s: u64) -> String {
    format!("{elapsed_s}s \u{00B7} compacting context\u{2026}")
}

#[cfg(test)]
#[path = "chat-compacting-tests.rs"]
mod tests;
