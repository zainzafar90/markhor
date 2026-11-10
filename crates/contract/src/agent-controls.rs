use serde::{Deserialize, Serialize};

use crate::agent_options::AgentOptions;

/* each adapter maps these to its native mechanism */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionMode {
    Ask,
    AutoAcceptEdits,
    Auto,
    FullAccess,
}

impl PermissionMode {
    pub const ALL: [Self; 4] = [
        Self::Ask,
        Self::AutoAcceptEdits,
        Self::Auto,
        Self::FullAccess,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ask => "ask",
            Self::AutoAcceptEdits => "auto_accept_edits",
            Self::Auto => "auto",
            Self::FullAccess => "full_access",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.as_str() == text)
    }

    /* low to high: ask is the lowest */
    pub fn rank(self) -> u8 {
        match self {
            Self::Ask => 0,
            Self::AutoAcceptEdits => 1,
            Self::Auto => 2,
            Self::FullAccess => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanMode {
    On,
    Off,
}

impl PlanMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::On => "on",
            Self::Off => "off",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "on" => Some(Self::On),
            "off" => Some(Self::Off),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnControls {
    pub permission_mode: PermissionMode,
    pub plan: PlanMode,
    /* None: the agent's own default */
    pub effort: Option<String>,
    pub options: AgentOptions,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_names_parse_back_to_the_same_mode() {
        for mode in PermissionMode::ALL {
            assert_eq!(PermissionMode::parse(mode.as_str()), Some(mode));
        }

        assert_eq!(PermissionMode::parse("bypass"), None);
        assert_eq!(PlanMode::parse("on"), Some(PlanMode::On));
        assert_eq!(PlanMode::parse("yes"), None);
    }
}
