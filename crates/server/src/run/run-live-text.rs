use markhor_contract::stderr_redact::redact_line;

pub const TAIL_BYTES: usize = 64 * 1024;
pub const TAIL_LINES: usize = 200;
/* all running tools together */
pub const TOTAL_BYTES: usize = 8 * 1024 * 1024;
/* carriage return ends a replaceable line */
pub const END: [char; 2] = ['\n', '\r'];

/* last lines within both limits */
pub fn capped(text: &str) -> &str {
    let by_lines = match text.match_indices('\n').rev().nth(TAIL_LINES) {
        Some((at, _)) => &text[at + 1..],
        None => text,
    };

    if by_lines.len() <= TAIL_BYTES {
        return by_lines;
    }

    let mut start = by_lines.len() - TAIL_BYTES;

    while !by_lines.is_char_boundary(start) {
        start += 1;
    }

    &by_lines[start..]
}

/* half a line may hide its key */
pub fn capped_lines(text: &str) -> &str {
    let kept = capped(text);
    let cut_at = text.len() - kept.len();

    if cut_at == 0 || matches!(text.as_bytes()[cut_at - 1], b'\n' | b'\r') {
        return kept;
    }

    kept.find(END).map_or("", |end| &kept[end + 1..])
}

pub fn masked(lines: &str) -> String {
    lines
        .split_inclusive(END)
        .map(|line| match line.strip_suffix(END) {
            Some(body) => redact_line(body) + &line[body.len()..],
            None => redact_line(line),
        })
        .collect()
}

/* \r lines yield to the next line */
pub fn fold_progress(base: &mut String, add: &str) {
    for part in add.split_inclusive(END) {
        if base.ends_with('\r') {
            if part == "\n" {
                base.pop();
                base.push('\n');
                continue;
            }

            let keep = base[..base.len() - 1].rfind(END).map_or(0, |at| at + 1);

            base.truncate(keep);
        }

        base.push_str(part);
    }
}

#[cfg(test)]
#[path = "run-live-text-tests.rs"]
mod tests;
