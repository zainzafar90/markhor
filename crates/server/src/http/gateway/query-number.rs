use std::str::FromStr;

use serde::{Deserialize, Deserializer, de::Error};

/* `?before=` means absent, as the contract writes it */
pub fn empty_as_none<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: FromStr,
{
    let text = Option::<String>::deserialize(deserializer)?;

    match text.as_deref().map(str::trim) {
        None | Some("") => Ok(None),
        Some(number) => number
            .parse()
            .map(Some)
            .map_err(|_| D::Error::custom(format!("{number} is not a number"))),
    }
}
