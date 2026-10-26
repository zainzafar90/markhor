/* a plain BCP 47 tag; it reaches the system speech API */
pub fn valid_tag(tag: &str) -> bool {
    let mut parts = tag.split('-');
    let language = parts.next().unwrap_or_default();
    let rest: Vec<&str> = parts.collect();

    (2..=3).contains(&language.len())
        && language.bytes().all(|byte| byte.is_ascii_alphabetic())
        && rest.len() <= 3
        && rest.iter().all(|part| {
            (2..=8).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_alphanumeric())
        })
}

/* the system's identifiers use `_`; the page uses `-` */
pub fn page_tag(identifier: &str) -> String {
    identifier.replace('_', "-")
}

/* the system takes `_` as well as `-` */
pub fn system_tag(tag: &str) -> String {
    tag.replace('-', "_")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_language_tags_pass() {
        for tag in ["en", "en-GB", "de-DE", "zh-Hans-CN", "yue-HK"] {
            assert!(valid_tag(tag), "{tag}");
        }
    }

    #[test]
    fn anything_that_is_not_a_tag_is_refused() {
        for tag in [
            "",
            "e",
            "english",
            "en_GB",
            "en-",
            "-en",
            "en-GB; rm -rf",
            "<script>",
            "en-GB-x-a-b-c",
            "en-GB-US-FR-DE",
            "ñ",
        ] {
            assert!(!valid_tag(tag), "{tag}");
        }
    }

    #[test]
    fn tags_convert_between_the_page_and_system_spellings() {
        assert_eq!(page_tag("en_GB"), "en-GB");
        assert_eq!(system_tag("en-GB"), "en_GB");
    }
}
