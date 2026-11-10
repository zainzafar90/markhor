use super::codecolour_kind::CodeKind;

/* whole lines: + added, - removed, @@ hunk header */
pub fn scan_diff(chars: &[char]) -> Vec<(usize, usize, CodeKind)> {
    let mut spans = Vec::new();
    let mut start = 0;

    while start < chars.len() {
        let end = (start..chars.len())
            .find(|&k| chars[k] == '\n')
            .unwrap_or(chars.len());

        if let Some(kind) = line_kind(&chars[start..end]) {
            spans.push((start, end, kind));
        }
        start = end + 1;
    }

    spans
}

fn line_kind(line: &[char]) -> Option<CodeKind> {
    match line {
        ['+', '+', '+', ..] | ['-', '-', '-', ..] => None,
        ['+', ..] => Some(CodeKind::Added),
        ['-', ..] => Some(CodeKind::Removed),
        ['@', '@', ..] => Some(CodeKind::Keyword),
        _ => None,
    }
}
