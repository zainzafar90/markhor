use serde::{Deserialize, Serialize};

/* per chat; None: the agent's own default */
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentOptions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fast_mode: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thinking: Option<bool>,
}

impl AgentOptions {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/* null fields stay unchanged; all null is invalid */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentOptionsChange {
    #[serde(default)]
    pub fast_mode: Option<bool>,
    #[serde(default)]
    pub thinking: Option<bool>,
    /* a change from an older revision conflicts */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_settings_revision: Option<u64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_options_stay_off_the_wire_and_read_back() {
        let set = AgentOptions {
            fast_mode: Some(true),
            thinking: None,
        };

        assert_eq!(
            serde_json::to_string(&AgentOptions::default()).unwrap(),
            "{}"
        );
        assert_eq!(
            serde_json::to_string(&set).unwrap(),
            r#"{"fast_mode":true}"#
        );
        assert_eq!(
            serde_json::from_str::<AgentOptions>(r#"{"fast_mode":true}"#).unwrap(),
            set
        );
        assert!(serde_json::from_str::<AgentOptions>(r#"{"turbo":true}"#).is_err());
    }
}
