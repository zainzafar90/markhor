/* '&#x10FFFF;' is the longest */
const MAX_ENTITY: usize = 10;

pub fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        let window = &tail.as_bytes()[..tail.len().min(MAX_ENTITY)];
        let decoded = window
            .iter()
            .position(|byte| *byte == b';')
            .and_then(|end| entity(&tail[1..end]).map(|ch| (ch, end)));

        match decoded {
            Some((ch, end)) => {
                out.push(ch);
                rest = &tail[end + 1..];
            }
            None => {
                out.push('&');
                rest = &tail[1..];
            }
        }
    }

    out.push_str(rest);

    out
}

fn entity(name: &str) -> Option<char> {
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => {
            let digits = name.strip_prefix('#')?;
            let code = match digits.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => digits.parse().ok()?,
            };

            char::from_u32(code)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flood_of_bare_ampersands_stays_literal_and_fast() {
        let flood = "&".repeat(2_000_000);
        let started = std::time::Instant::now();

        assert_eq!(decode_entities(&flood), flood);
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
    }

    #[test]
    fn real_entities_still_decode() {
        assert_eq!(
            decode_entities("a &amp; &#x10FFFF; &#65; &lt;"),
            "a & \u{10FFFF} A <"
        );
    }
}
