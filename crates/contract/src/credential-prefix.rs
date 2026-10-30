use crate::stderr_redact::CREDENTIAL_PREFIXES;

const STARTS: [bool; 256] = {
    let mut starts = [false; 256];
    let mut at = 0;

    while at < CREDENTIAL_PREFIXES.len() {
        starts[CREDENTIAL_PREFIXES[at].as_bytes()[0] as usize] = true;
        at += 1;
    }

    starts
};

pub fn credential_prefix(text: &str) -> Option<&'static str> {
    let first = *text.as_bytes().first()?;

    if !STARTS[usize::from(first)] {
        return None;
    }

    CREDENTIAL_PREFIXES
        .iter()
        .copied()
        .find(|prefix| text.starts_with(prefix))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_prefix_is_found_and_plain_text_is_kept() {
        for prefix in CREDENTIAL_PREFIXES {
            assert_eq!(credential_prefix(&format!("{prefix}value")), Some(prefix));
        }

        for text in ["", "clé", "s", "great", "marks"] {
            assert_eq!(credential_prefix(text), None);
        }
    }
}
