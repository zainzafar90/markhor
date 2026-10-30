const MAX_CHARS: usize = 40;

/* the OS hostname, cleaned for display; None when unreadable */
pub fn machine_name() -> Option<String> {
    let mut buffer = [0u8; 256];
    /* SAFETY: the buffer outlives the call */
    let status = unsafe { libc::gethostname(buffer.as_mut_ptr().cast(), buffer.len()) };

    if status != 0 {
        return None;
    }

    let end = buffer.iter().position(|byte| *byte == 0)?;

    clean_machine_name(&String::from_utf8_lossy(&buffer[..end]))
}

pub fn clean_machine_name(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let stem = match trimmed.len().checked_sub(".local".len()) {
        Some(at)
            if trimmed.is_char_boundary(at) && trimmed[at..].eq_ignore_ascii_case(".local") =>
        {
            &trimmed[..at]
        }
        _ => trimmed,
    };
    let kept: String = stem
        .chars()
        .filter(|ch| ch.is_alphanumeric() || matches!(ch, '-' | '_' | '.' | ' ' | '\''))
        .take(MAX_CHARS)
        .collect();
    let name = kept.trim();

    if name.is_empty() {
        return None;
    }

    Some(name.to_owned())
}

#[cfg(test)]
#[path = "machine-name-tests.rs"]
mod tests;
