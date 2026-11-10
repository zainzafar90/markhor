#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum DiffLineKind {
    Add,
    Remove,
    Context,
    Hunk,
    Meta,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct DiffLine {
    pub kind: DiffLineKind,
    pub text: String,
}

/* more lines than a phone scrolls comfortably */
pub const MAX_PATCH_LINES: usize = 4_000;

/* None when the patch exceeds the line cap */
pub fn classify(patch: &str) -> Option<Vec<DiffLine>> {
    let mut in_hunk = false;
    let mut lines = Vec::new();

    for text in patch.lines() {
        if lines.len() == MAX_PATCH_LINES {
            return None;
        }

        let kind = line_kind(text, in_hunk);

        in_hunk = in_hunk || kind == DiffLineKind::Hunk;
        lines.push(DiffLine {
            kind,
            text: text.to_owned(),
        });
    }

    Some(lines)
}

fn line_kind(text: &str, in_hunk: bool) -> DiffLineKind {
    if text.starts_with("@@") {
        return DiffLineKind::Hunk;
    }

    if !in_hunk {
        return DiffLineKind::Meta;
    }

    match text.as_bytes().first() {
        Some(b'+') => DiffLineKind::Add,
        Some(b'-') => DiffLineKind::Remove,
        Some(b'\\') => DiffLineKind::Meta,
        _ => DiffLineKind::Context,
    }
}
