use serde::{Deserialize, Serialize};

use crate::ffi::ffi_error::CoreError;

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pairing {
    pub origin: String,
    pub token: Option<String>,
    /* random per claim; a same-origin re-pair keeps the earlier one */
    pub pairing_id: String,
    /* random per vault save */
    pub credential_id: String,
}

impl Pairing {
    pub fn new(origin: String, token: Option<String>) -> Self {
        Self {
            origin,
            token,
            pairing_id: uuid::Uuid::now_v7().to_string(),
            credential_id: uuid::Uuid::now_v7().to_string(),
        }
    }
}

impl std::fmt::Debug for Pairing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Pairing")
            .field("origin", &self.origin)
            .finish_non_exhaustive()
    }
}

fn corrupt(reason: &str) -> CoreError {
    CoreError::Storage {
        transient: false,
        reason: reason.to_owned(),
    }
}

pub fn encode(pairing: Option<&Pairing>) -> Result<String, CoreError> {
    serde_json::to_string(&pairing).map_err(|_| corrupt("Cannot encode the pairing."))
}

pub fn decode(saved: &str) -> Result<Option<Pairing>, CoreError> {
    serde_json::from_str(saved).map_err(|_| corrupt("The saved pairing is invalid."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restoring_absence_writes_a_readable_tombstone() {
        let saved = encode(None).unwrap();

        assert_eq!(saved, "null");
        assert!(decode(&saved).unwrap().is_none());
    }

    #[test]
    fn a_saved_pairing_and_its_token_round_trip() {
        let saved = r#"{"origin":"https://old.test","token":"old-token","pairing_id":"p1","credential_id":"c1"}"#;
        let pairing = decode(saved).unwrap().unwrap();
        let restored = decode(&encode(Some(&pairing)).unwrap()).unwrap().unwrap();

        assert_eq!(restored.origin, "https://old.test");
        assert_eq!(restored.token.as_deref(), Some("old-token"));
        assert_eq!(restored.pairing_id, "p1");
        assert_eq!(restored.credential_id, "c1");
        assert!(decode(r#"{"origin":"https://a.test","token":"t"}"#).is_err());
        assert!(decode(r#"{"origin":"https://a.test","token":"t","pairing_id":"p"}"#).is_err());

        let error = decode("malformed-secret").unwrap_err().to_string();

        assert!(error.contains("invalid"));
        assert!(!error.contains("secret"));
    }

    #[test]
    fn debug_output_hides_the_token() {
        let pairing = Pairing::new("https://a.test".into(), Some("hunter2".into()));

        assert!(!format!("{pairing:?}").contains("hunter2"));
    }
}
