use crate::mobile::state::Pairing;

pub fn decode(saved: &str) -> Result<Option<Pairing>, String> {
    serde_json::from_str(saved).map_err(|_| "The saved pairing is invalid.".to_owned())
}

pub fn encode(pairing: Option<&Pairing>) -> Result<String, String> {
    serde_json::to_string(&pairing).map_err(|_| "Cannot encode the pairing.".to_owned())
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
    fn existing_v2_records_and_restored_tokens_round_trip() {
        let legacy = r#"{"origin":"https://old.test","token":"old-token"}"#;
        let pairing = decode(legacy).unwrap().unwrap();
        let saved = encode(Some(&pairing)).unwrap();
        let restored = decode(&saved).unwrap().unwrap();

        assert_eq!(restored.origin, "https://old.test");
        assert_eq!(restored.token.as_deref(), Some("old-token"));
        let error = decode("malformed-secret").err().unwrap();

        assert!(error.contains("invalid"));
        assert!(!error.contains("secret"));
    }
}
