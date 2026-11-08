use markhor_contract::pull_request_facts::{PrFailure, PrFailureClass};
use serde::{Deserialize, Deserializer};

use crate::pull_request::failure::failure;

/* absent is None, null is Some(None) */
pub fn present<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

/* absent pageInfo reads as the last page */
#[derive(Debug, Default, Deserialize)]
pub struct PageInfo {
    #[serde(rename = "hasNextPage")]
    pub more: bool,
    #[serde(rename = "endCursor")]
    pub end: Option<String>,
}

impl PageInfo {
    pub fn cursor(&self) -> Option<String> {
        self.more.then(|| self.end.clone()).flatten()
    }
}

#[derive(Debug, Deserialize)]
pub struct Author {
    pub login: String,
    #[serde(rename = "__typename", default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub is_bot: bool,
}

impl Author {
    pub fn bot(&self) -> bool {
        self.is_bot || self.kind.as_deref() == Some("Bot") || self.login.ends_with("[bot]")
    }
}

pub fn author_name(author: Option<&Author>) -> String {
    author.map_or_else(|| "ghost".to_owned(), |each| each.login.clone())
}

pub fn unreadable(what: &str, error: impl std::fmt::Display) -> PrFailure {
    tracing::warn!(what, %error, "gh reply could not be read");

    failure(PrFailureClass::GhUnreachable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bot_is_known_by_type_flag_or_login_suffix() {
        let by_type: Author = serde_json::from_str(r#"{"login":"x","__typename":"Bot"}"#).unwrap();
        let by_flag: Author = serde_json::from_str(r#"{"login":"x","is_bot":true}"#).unwrap();
        let by_name: Author = serde_json::from_str(r#"{"login":"app[bot]"}"#).unwrap();
        let person: Author =
            serde_json::from_str(r#"{"login":"zain","__typename":"User"}"#).unwrap();

        assert!(by_type.bot() && by_flag.bot() && by_name.bot());
        assert!(!person.bot());
    }

    #[test]
    fn a_missing_author_reads_as_ghost() {
        assert_eq!(author_name(None), "ghost");
    }

    #[test]
    fn present_tells_null_from_absent() {
        #[derive(Deserialize)]
        struct Probe {
            #[serde(default, deserialize_with = "present")]
            field: Option<Option<u8>>,
        }

        let absent: Probe = serde_json::from_str("{}").unwrap();
        let null: Probe = serde_json::from_str(r#"{"field":null}"#).unwrap();
        let set: Probe = serde_json::from_str(r#"{"field":3}"#).unwrap();

        assert_eq!(absent.field, None);
        assert_eq!(null.field, Some(None));
        assert_eq!(set.field, Some(Some(3)));
    }
}
