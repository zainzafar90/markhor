use markhor_contract::context_window::CompactTrigger;
use markhor_contract::event::Event;
use markhor_contract::run_end::NoticeKind;

use crate::chat::chat_cache_notice::format_tokens;
use crate::chat::chat_wait::WaitState;

/* boundary, end or failure clears it */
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

/* only a running turn shows it */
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
        (Some(from), Some(to)) => format!(
            "{title} \u{b7} {} \u{2192} {}",
            format_tokens(from),
            format_tokens(to)
        ),
        (Some(from), None) => format!("{title} \u{b7} was {}", format_tokens(from)),
        (None, Some(to)) => format!("{title} \u{b7} now {}", format_tokens(to)),
        (None, None) => title.to_owned(),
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
