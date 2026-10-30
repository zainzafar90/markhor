use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use std::time::Duration;

use markhor_contract::ids::ConversationId;
use tokio::time::Instant;

use crate::sync::poison_lock::lock;

pub const CALLS_PER_MINUTE: usize = 120;
pub const CREATES_PER_MINUTE: usize = 6;

const WINDOW: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Budget {
    Calls,
    Creates,
}

impl Budget {
    fn limit(self) -> usize {
        match self {
            Self::Calls => CALLS_PER_MINUTE,
            Self::Creates => CREATES_PER_MINUTE,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Calls => "tool calls",
            Self::Creates => "new chats",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limited {
    pub retry_after_secs: u64,
    /* only the first refusal in a window is journaled */
    pub first: bool,
}

#[derive(Default)]
struct Window {
    at: VecDeque<Instant>,
    noted: bool,
}

/* per calling chat, so a new run does not reset it */
#[derive(Default)]
pub struct CallWindows {
    windows: Mutex<HashMap<(ConversationId, Budget), Window>>,
}

impl CallWindows {
    pub fn admit(&self, chat: ConversationId, budget: Budget) -> Result<(), Limited> {
        self.admit_at(chat, budget, Instant::now())
    }

    fn admit_at(&self, chat: ConversationId, budget: Budget, now: Instant) -> Result<(), Limited> {
        let mut windows = lock(&self.windows);

        windows.retain(|_, window| {
            window
                .at
                .back()
                .is_some_and(|last| now.saturating_duration_since(*last) < WINDOW)
        });

        let window = windows.entry((chat, budget)).or_default();

        while window
            .at
            .front()
            .is_some_and(|first| now.saturating_duration_since(*first) >= WINDOW)
        {
            window.at.pop_front();
            window.noted = false;
        }

        if window.at.len() < budget.limit() {
            window.at.push_back(now);

            return Ok(());
        }

        let oldest = window.at.front().copied().unwrap_or(now);
        let wait = WINDOW.saturating_sub(now.saturating_duration_since(oldest));
        let first = !window.noted;

        window.noted = true;

        Err(Limited {
            retry_after_secs: wait.as_secs().max(1),
            first,
        })
    }
}

#[cfg(test)]
#[path = "mcp-limits-tests.rs"]
mod tests;
