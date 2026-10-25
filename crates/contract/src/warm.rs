use std::future::Future;
use std::pin::Pin;
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::ids::{ConversationId, EnvironmentId};

#[path = "warm-parking.rs"]
mod parking;

pub use parking::Parking;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WarmCap {
    Two,
    Five,
    Unlimited,
}

impl WarmCap {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Two => "two",
            Self::Five => "five",
            Self::Unlimited => "unlimited",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [Self::Two, Self::Five, Self::Unlimited]
            .into_iter()
            .find(|cap| cap.as_str() == text)
    }

    /* None: no limit */
    pub fn limit(self) -> Option<usize> {
        match self {
            Self::Two => Some(2),
            Self::Five => Some(5),
            Self::Unlimited => None,
        }
    }
}

/* one per server */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WarmChatsSettings {
    pub enabled: bool,
    pub cap: WarmCap,
}

impl Default for WarmChatsSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            cap: WarmCap::Two,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WarmChatsReply {
    pub environment_id: EnvironmentId,
    pub enabled: bool,
    pub cap: WarmCap,
    pub idle_minutes: u64,
    /* chats whose agent is parked now */
    pub warm: Vec<ConversationId>,
}

/* a release's cleanup: Err keeps its record */
pub type WarmRelease = Pin<Box<dyn Future<Output = Result<(), String>> + Send>>;

pub fn released() -> WarmRelease {
    Box::pin(std::future::ready(Ok(())))
}

/* what a parked agent did since parking */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WarmActivity {
    /* background work still running */
    pub busy: bool,
    pub last_output: Option<Instant>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caps_parse_back_and_name_their_limit() {
        for cap in [WarmCap::Two, WarmCap::Five, WarmCap::Unlimited] {
            assert_eq!(WarmCap::parse(cap.as_str()), Some(cap));
        }

        assert_eq!(WarmCap::Five.limit(), Some(5));
        assert_eq!(WarmCap::Unlimited.limit(), None);
        assert_eq!(WarmCap::parse("3"), None);
    }
}
