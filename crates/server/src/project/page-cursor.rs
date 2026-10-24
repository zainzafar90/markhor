use crate::op_error::OpError;

/* opaque to clients; hex keeps it URL-safe */
pub fn encode_cursor(text: &str) -> String {
    text.bytes().map(|byte| format!("{byte:02x}")).collect()
}

pub fn decode_cursor(cursor: &str) -> Result<String, OpError> {
    let bad = || OpError::invalid("cursor is not one this server made");

    if cursor.is_empty() || !cursor.len().is_multiple_of(2) {
        return Err(bad());
    }

    let bytes = (0..cursor.len())
        .step_by(2)
        .map(|index| {
            cursor
                .get(index..index + 2)
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
        })
        .collect::<Option<Vec<u8>>>()
        .ok_or_else(bad)?;

    String::from_utf8(bytes).map_err(|_| bad())
}

pub fn page_limit(limit: Option<u32>, default: u32, max: u32) -> Result<u32, OpError> {
    match limit {
        None => Ok(default),
        Some(limit) if (1..=max).contains(&limit) => Ok(limit),
        Some(_) => Err(OpError::invalid(format!("limit must be 1 to {max}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::{decode_cursor, encode_cursor};

    #[test]
    fn cursors_round_trip_and_refuse_garbage() {
        let text = "2026-10-24T03:00:00.000Z\nnaïve & #name";

        assert_eq!(decode_cursor(&encode_cursor(text)).unwrap(), text);
        assert!(decode_cursor("zz").is_err());
        assert!(decode_cursor("abc").is_err());
        assert!(decode_cursor("").is_err());
    }
}
