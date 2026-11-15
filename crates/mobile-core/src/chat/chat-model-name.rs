/* mirrors web runModelName: "claude-opus-5-5-20261001" is "Opus 5.5" */
pub fn run_model_name(id: &str) -> String {
    let id = id.strip_prefix("claude-").unwrap_or(id);
    let id = strip_date(id);
    let words: Vec<&str> = id.split('-').collect();
    let version = words
        .iter()
        .copied()
        .filter(|word| is_number(word))
        .collect::<Vec<_>>()
        .join(".");
    let mut parts: Vec<String> = words
        .iter()
        .filter(|word| !is_number(word))
        .map(|word| capital(word))
        .collect();

    parts.push(version);
    parts.retain(|part| !part.is_empty());
    parts.join(" ")
}

fn is_number(word: &str) -> bool {
    !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_digit())
}

fn strip_date(id: &str) -> &str {
    match id.rsplit_once('-') {
        Some((head, tail)) if tail.len() == 8 && is_number(tail) => head,
        _ => id,
    }
}

fn capital(word: &str) -> String {
    let mut chars = word.chars();

    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::run_model_name;

    #[test]
    fn a_dated_claude_id_reads_short() {
        assert_eq!(run_model_name("claude-opus-5-5-20261001"), "Opus 5.5");
        assert_eq!(run_model_name("claude-sonnet-5-5"), "Sonnet 5.5");
    }

    #[test]
    fn other_ids_follow_the_web_rule() {
        assert_eq!(run_model_name("opus"), "Opus");
        assert_eq!(run_model_name("gpt-6-1-sol"), "Gpt Sol 6.1");
        assert_eq!(run_model_name(""), "");
    }
}
