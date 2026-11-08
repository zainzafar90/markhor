/* query pairs, percent-decoded; none when malformed */
pub fn pairs(query: &str) -> Option<Vec<(String, String)>> {
    query
        .split('&')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let (key, value) = part.split_once('=').unwrap_or((part, ""));

            Some((decode(key)?, decode(value)?))
        })
        .collect()
}

fn decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;

    while at < bytes.len() {
        match bytes[at] {
            b'%' => {
                let hex = text.get(at + 1..at + 3)?;

                out.push(u8::from_str_radix(hex, 16).ok()?);
                at += 3;
            }
            b'+' => {
                out.push(b' ');
                at += 1;
            }
            byte => {
                out.push(byte);
                at += 1;
            }
        }
    }

    String::from_utf8(out).ok()
}

/* exactly one non-empty value, or none */
pub fn single(found: &[(String, String)], key: &str) -> Option<String> {
    let mut values = found.iter().filter(|(name, _)| name == key);
    let first = values.next()?;

    match values.next() {
        None if !first.1.is_empty() => Some(first.1.clone()),
        _ => None,
    }
}

pub fn count(found: &[(String, String)], key: &str) -> usize {
    found.iter().filter(|(name, _)| name == key).count()
}
