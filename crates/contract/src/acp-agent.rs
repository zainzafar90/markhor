use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub const ACP_ID_MAX: usize = 32;

/* reaches argv and paths: a-z, 0-9, dash */
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AcpAgentId(String);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("an ACP agent id must be 1 to {ACP_ID_MAX} of a-z, 0-9 and -, not starting with -: {0:?}")]
pub struct AcpAgentIdError(String);

impl AcpAgentId {
    pub fn parse(text: &str) -> Result<Self, AcpAgentIdError> {
        let allowed = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
        let valid = !text.is_empty()
            && text.len() <= ACP_ID_MAX
            && !text.starts_with('-')
            && text.bytes().all(allowed);

        match valid {
            true => Ok(Self(text.to_owned())),
            false => Err(AcpAgentIdError(text.chars().take(ACP_ID_MAX + 1).collect())),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for AcpAgentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for AcpAgentId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for AcpAgentId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;

        Self::parse(&text).map_err(serde::de::Error::custom)
    }
}

/* what the UI may offer for one agent */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcpAgentCapabilities {
    pub steer: bool,
    pub fork: bool,
    pub model_in_place: bool,
}

/* what the last launch showed; never probed */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AcpAgentReach {
    Untried,
    Reachable,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcpAgentStatus {
    pub reach: AcpAgentReach,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failure: Option<String>,
}

/* listing never exposes command, args or env */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcpAgentInfo {
    pub id: AcpAgentId,
    pub label: String,
    /* absent: older server */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<AcpAgentStatus>,
    /* absent: older server, nothing enabled */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<AcpAgentCapabilities>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_that_could_reach_argv_or_a_path_are_refused() {
        for bad in [
            "",
            "-x",
            "Hermes",
            "a b",
            "a/b",
            "a..b",
            "é",
            &"x".repeat(33),
        ] {
            assert!(AcpAgentId::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_stored_id_parses_back_and_a_bad_wire_id_does_not_deserialize() {
        let id = AcpAgentId::parse("gemini-cli").unwrap_or_else(|error| panic!("{error}"));
        let wire = serde_json::to_string(&id).unwrap_or_default();

        assert_eq!(wire, "\"gemini-cli\"");
        assert!(serde_json::from_str::<AcpAgentId>("\"../x\"").is_err());
    }
}
