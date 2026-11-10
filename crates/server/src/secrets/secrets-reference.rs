pub const SCHEME: &str = "op://";
const MAX_LEN: usize = 512;

pub fn is_reference(value: &str) -> bool {
    value.starts_with(SCHEME)
}

fn segment_ok(segment: &str) -> bool {
    !segment.is_empty()
        && !segment.starts_with('.')
        && segment
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '_' | '.' | '-'))
}

/* vault/item/field or vault/item/section/field */
pub fn is_valid(value: &str) -> bool {
    let Some(path) = value.strip_prefix(SCHEME) else {
        return false;
    };
    let segments: Vec<&str> = path.split('/').collect();

    value.len() <= MAX_LEN
        && (3..=4).contains(&segments.len())
        && segments.iter().all(|s| segment_ok(s))
}
