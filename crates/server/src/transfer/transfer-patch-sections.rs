/* alone on a line; diff lines carry prefixes */
pub const UNSTAGED_MARK: &str = "markhor-unstaged\n";

/* old patches have no mark: all unstaged */
pub fn split_sections(patch: &[u8]) -> (Option<&[u8]>, &[u8]) {
    let mark = UNSTAGED_MARK.as_bytes();
    let spot = patch
        .windows(mark.len() + 1)
        .position(|window| window[0] == b'\n' && &window[1..] == mark);

    match spot {
        Some(at) => (Some(&patch[..=at]), &patch[at + 1 + mark.len()..]),
        None => (None, patch),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mark_splits_staged_from_unstaged() {
        let patch = b"diff a\n+x\nmarkhor-unstaged\ndiff b\n+y\n";
        let (staged, unstaged) = split_sections(patch);

        assert_eq!(staged, Some(&b"diff a\n+x\n"[..]));
        assert_eq!(unstaged, b"diff b\n+y\n");
    }

    #[test]
    fn a_patch_without_the_mark_is_all_unstaged() {
        let (staged, unstaged) = split_sections(b"diff a\n+x\n");

        assert_eq!(staged, None);
        assert_eq!(unstaged, b"diff a\n+x\n");
    }

    #[test]
    fn a_mark_inside_a_line_does_not_split() {
        let (staged, _) = split_sections(b"+markhor-unstaged\n");

        assert_eq!(staged, None);
    }
}
