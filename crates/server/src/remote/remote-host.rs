const MAX_HOST_CHARS: usize = 255;

fn name_ok(part: &str) -> bool {
    !part.is_empty()
        && !part.starts_with('-')
        && part
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/* ssh alias or [user@]hostname; nothing ssh could read as an option */
pub fn validate_host(raw: &str) -> Result<&str, String> {
    let host = raw.trim();
    let (user, name) = match host.split_once('@') {
        Some((user, name)) => (Some(user), name),
        None => (None, host),
    };
    let ok = host.len() <= MAX_HOST_CHARS && name_ok(name) && user.is_none_or(name_ok);

    match ok {
        true => Ok(host),
        false => Err(format!(
            "host must be an ssh alias or [user@]hostname (letters, digits, . _ -): {raw:?}"
        )),
    }
}
