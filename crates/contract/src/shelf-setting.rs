use serde::{Deserialize, Serialize};

use crate::ids::EnvironmentId;

/* how long a read, idle chat stays on the Deck */
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShelveAfter {
    #[serde(rename = "1")]
    Day,
    #[default]
    #[serde(rename = "3")]
    ThreeDays,
    #[serde(rename = "7")]
    Week,
    #[serde(rename = "14")]
    Fortnight,
    #[serde(rename = "never")]
    Never,
}

impl ShelveAfter {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Day => "1",
            Self::ThreeDays => "3",
            Self::Week => "7",
            Self::Fortnight => "14",
            Self::Never => "never",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "1" => Some(Self::Day),
            "3" => Some(Self::ThreeDays),
            "7" => Some(Self::Week),
            "14" => Some(Self::Fortnight),
            "never" => Some(Self::Never),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShelfSetting {
    pub after: ShelveAfter,
    pub keep_open_prs: bool,
}

impl Default for ShelfSetting {
    fn default() -> Self {
        Self {
            after: ShelveAfter::default(),
            keep_open_prs: true,
        }
    }
}

/* configured false: nobody saved a value, the fields are defaults */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShelfReply {
    pub environment_id: EnvironmentId,
    pub configured: bool,
    pub after: ShelveAfter,
    pub keep_open_prs: bool,
}

#[cfg(test)]
#[path = "shelf-setting-tests.rs"]
mod tests;
