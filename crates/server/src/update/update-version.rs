/* field order is the compare order */
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ReleaseVersion {
    major: u64,
    minor: u64,
    patch: u64,
    commits: u64,
}

/* set by scripts/release/release.sh; absent = source build */
const BUILT_TAG: Option<&str> = option_env!("MARKHOR_RELEASE_TAG");

/* this binary's release tag, if it parses */
pub fn built_release() -> Option<&'static str> {
    BUILT_TAG.filter(|tag| parse_release(tag).is_some())
}

fn number(text: &str) -> Option<u64> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }

    text.parse().ok()
}

/* vX.Y.Z or git describe's vX.Y.Z-N-gHASH; nothing else */
pub fn parse_release(tag: &str) -> Option<ReleaseVersion> {
    let rest = tag.strip_prefix('v')?;
    let (core, describe) = match rest.split_once('-') {
        Some((core, describe)) => (core, Some(describe)),
        None => (rest, None),
    };
    let mut parts = core.split('.');
    let major = number(parts.next()?)?;
    let minor = number(parts.next()?)?;
    let patch = number(parts.next()?)?;

    if parts.next().is_some() {
        return None;
    }

    let commits = match describe {
        None => 0,
        Some(describe) => {
            let (count, hash) = describe.split_once("-g")?;
            let hash_ok = (4..=40).contains(&hash.len())
                && hash
                    .bytes()
                    .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'));

            if !hash_ok {
                return None;
            }

            number(count)?
        }
    };

    Some(ReleaseVersion {
        major,
        minor,
        patch,
        commits,
    })
}

/* None: a side does not parse; no offer */
pub fn is_newer(current: &str, latest: &str) -> Option<bool> {
    Some(parse_release(latest)? > parse_release(current)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describe_commits_count_after_the_same_tag() {
        assert_eq!(
            is_newer("v0.1.0-719-g47275f2d", "v0.1.0-720-gabcdef12"),
            Some(true)
        );
        assert_eq!(
            is_newer("v0.1.0-720-gabcdef12", "v0.1.0-719-g47275f2d"),
            Some(false)
        );
        assert_eq!(
            is_newer("v0.1.0-719-g47275f2d", "v0.1.0-719-g47275f2d"),
            Some(false)
        );
    }

    #[test]
    fn a_higher_tag_beats_any_commit_count() {
        assert_eq!(is_newer("v0.1.0-719-g47275f2d", "v0.2.0"), Some(true));
        assert_eq!(is_newer("v0.2.0", "v0.1.0-999-g47275f2d"), Some(false));
        assert_eq!(is_newer("v0.9.9", "v0.10.0"), Some(true));
        assert_eq!(is_newer("v1.0.0", "v0.99.99"), Some(false));
        assert_eq!(is_newer("v0.1.0", "v0.1.0-1-g0000"), Some(true));
    }

    #[test]
    fn anything_else_is_not_compared() {
        for tag in [
            "47275f2d",
            "0.1.0",
            "v0.1",
            "v0.1.0.1",
            "v0.1.0-rc1",
            "v0.1.0-719",
            "v0.1.0-719-gXYZ",
            "v0.1.0-x-g47275f2d",
            "v0.1.0-719-g47275f2d-dirty",
            "v+1.0.0",
            "",
        ] {
            assert_eq!(parse_release(tag), None, "{tag}");
            assert_eq!(is_newer("v0.1.0", tag), None, "{tag}");
            assert_eq!(is_newer(tag, "v9.0.0"), None, "{tag}");
        }
    }
}
