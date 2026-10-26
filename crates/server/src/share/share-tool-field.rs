/* reads a string field from a JSON preview that may be cut short */
pub fn preview_field(preview: &str, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| field(preview, key))
}

fn field(preview: &str, key: &str) -> Option<String> {
    let marker = format!("\"{key}\"");
    let after = &preview[preview.find(&marker)? + marker.len()..];
    let value = after.trim_start().strip_prefix(':')?.trim_start();
    let raw = value.strip_prefix('"')?;
    let end = closing_quote(raw).unwrap_or(raw.len());
    let text = &raw[..end];

    if text.is_empty() {
        return None;
    }

    /* a cut inside an escape stays as written */
    Some(serde_json::from_str(&format!("\"{text}\"")).unwrap_or_else(|_| text.to_owned()))
}

fn closing_quote(raw: &str) -> Option<usize> {
    let mut escaped = false;

    for (at, c) in raw.char_indices() {
        match (escaped, c) {
            (true, _) => escaped = false,
            (false, '\\') => escaped = true,
            (false, '"') => return Some(at),
            _ => {}
        }
    }

    None
}

/* a path in the chat folder is relative; any other is a bare name */
pub fn shown_path(path: &str, cwd: &str) -> String {
    let root = cwd.trim_end_matches('/');

    match path
        .strip_prefix(root)
        .and_then(|rest| rest.strip_prefix('/'))
    {
        Some(inside) if !root.is_empty() && !inside.is_empty() => inside.to_owned(),
        _ => path.rsplit('/').next().unwrap_or(path).to_owned(),
    }
}

/* "Exit code 1", "exit code: 2", "exited with code 3" */
pub fn exit_code(output: &str) -> Option<u32> {
    let lower = output.to_ascii_lowercase();

    ["exit code", "exited with code", "exit status"]
        .iter()
        .find_map(|phrase| {
            let rest = &lower[lower.find(phrase)? + phrase.len()..];
            let digits: String = rest
                .trim_start_matches([' ', ':'])
                .chars()
                .take_while(char::is_ascii_digit)
                .collect();

            digits.parse().ok()
        })
}
