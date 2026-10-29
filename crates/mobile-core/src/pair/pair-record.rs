use serde::{Deserialize, Serialize};

use crate::ffi::ffi_error::CoreError;

/* same JSON as the Tauri shell wrote (T3) */
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pairing {
    pub origin: String,
    pub token: Option<String>,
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

pub fn decode(saved: &str) -> Result<Option<Pairing>, CoreError> {
    serde_json::from_str(saved).map_err(|_| corrupt("The saved pairing is invalid."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restoring_absence_writes_a_readable_tombstone() {
        assert!(decode("null").unwrap().is_none());
    }

    #[test]
    fn existing_v2_records_and_restored_tokens_round_trip() {
        let legacy = r#"{"origin":"https://old.test","token":"old-token"}"#;
        let pairing = decode(legacy).unwrap().unwrap();
        assert_eq!(pairing.origin, "https://old.test");
        assert_eq!(pairing.token.as_deref(), Some("old-token"));

        let error = decode("malformed-secret").unwrap_err().to_string();

        assert!(error.contains("invalid"));
        assert!(!error.contains("secret"));
    }

    #[test]
    fn debug_output_hides_the_token() {
        let pairing = Pairing {
            origin: "https://a.test".into(),
            token: Some("hunter2".into()),
        };

        assert!(!format!("{pairing:?}").contains("hunter2"));
    }
}
