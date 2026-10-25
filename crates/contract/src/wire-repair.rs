use serde_json::Value;

const REPLACEMENT: &str = "\\uFFFD";

/* repairs lone surrogates, drops null fields */
pub fn parse_lenient(line: &str) -> Result<Value, serde_json::Error> {
    let mut value: Value = match serde_json::from_str(line) {
        Ok(value) => value,
        Err(_) => serde_json::from_str(&repair_surrogates(line))?,
    };

    strip_nulls(&mut value);

    Ok(value)
}

/* null object fields fall back to serde defaults */
pub fn strip_nulls(value: &mut Value) {
    match value {
        Value::Object(fields) => {
            fields.retain(|_, field| !field.is_null());
            fields.values_mut().for_each(strip_nulls);
        }
        Value::Array(items) => items.iter_mut().for_each(strip_nulls),
        _ => {}
    }
}

/* text cut mid-emoji leaves half a pair */
pub fn repair_surrogates(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::with_capacity(line.len());
    let mut index = 0;

    while index < chars.len() {
        if chars[index] != '\\' {
            out.push(chars[index]);
            index += 1;
            continue;
        }

        let Some(unit) = escape_at(&chars, index) else {
            out.extend(chars.get(index..index + 2).unwrap_or(&chars[index..]));
            index += 2;
            continue;
        };

        let paired = match unit {
            0xD800..=0xDBFF => escape_at(&chars, index + 6).is_some_and(is_low),
            0xDC00..=0xDFFF => false,
            _ => {
                out.extend(&chars[index..index + 6]);
                index += 6;
                continue;
            }
        };

        if paired {
            out.extend(&chars[index..index + 12]);
            index += 12;
        } else {
            out.push_str(REPLACEMENT);
            index += 6;
        }
    }

    out
}

fn is_low(unit: u32) -> bool {
    (0xDC00..=0xDFFF).contains(&unit)
}

fn escape_at(chars: &[char], index: usize) -> Option<u32> {
    if chars.get(index) != Some(&'\\') || chars.get(index + 1) != Some(&'u') {
        return None;
    }

    let hex: String = chars.get(index + 2..index + 6)?.iter().collect();

    u32::from_str_radix(&hex, 16).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lone_surrogate_becomes_a_replacement_and_pairs_survive() {
        let line = r#"{"text":"cut \uD83D","pair":"😀","low":"\uDE00 x","esc":"\\uD83D"}"#;
        let value = parse_lenient(line).unwrap_or_default();

        assert_eq!(value["text"], "cut \u{fffd}");
        assert_eq!(value["pair"], "\u{1f600}");
        assert_eq!(value["low"], "\u{fffd} x");
        assert_eq!(value["esc"], "\\uD83D");
    }

    #[test]
    fn null_fields_are_dropped_at_every_depth() {
        let value = parse_lenient(r#"{"usage":null,"a":{"b":null,"c":1},"list":[{"d":null}]}"#)
            .unwrap_or_default();

        assert_eq!(value, serde_json::json!({ "a": { "c": 1 }, "list": [{}] }));
    }

    #[test]
    fn broken_json_is_still_an_error() {
        assert!(parse_lenient("{\"type\":").is_err());
    }
}
