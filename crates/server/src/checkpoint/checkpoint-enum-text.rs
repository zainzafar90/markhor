use serde::de::DeserializeOwned;

use crate::op_error::OpError;

/* the stored text of a unit enum */
pub fn enum_text<T: serde::Serialize>(value: &T) -> Result<String, OpError> {
    match serde_json::to_value(value)? {
        serde_json::Value::String(text) => Ok(text),
        other => Err(OpError::Persistence(format!("enum stored as {other}"))),
    }
}

pub fn parse_enum<T: DeserializeOwned>(text: &str) -> Result<T, OpError> {
    serde_json::from_value(serde_json::Value::String(text.to_owned()))
        .map_err(|_| OpError::Persistence(format!("checkpoint row holds unknown value {text:?}")))
}

pub fn optional_enum<T: DeserializeOwned>(text: Option<String>) -> Result<Option<T>, OpError> {
    text.map(|text| parse_enum(&text)).transpose()
}

#[cfg(test)]
mod tests {
    use markhor_contract::checkpoint::CheckpointStatus;

    use super::*;

    #[test]
    fn an_enum_round_trips_through_its_text() {
        let text = enum_text(&CheckpointStatus::Dropped).unwrap();

        assert_eq!(
            parse_enum::<CheckpointStatus>(&text).unwrap(),
            CheckpointStatus::Dropped
        );
    }

    #[test]
    fn unknown_text_is_a_persistence_error() {
        assert!(matches!(
            parse_enum::<CheckpointStatus>("bogus"),
            Err(OpError::Persistence(_))
        ));
    }
}
