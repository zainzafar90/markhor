use url::Url;

use crate::ffi::ffi_error::CoreError;
use crate::pair::pair_origin::{has_owner_token, has_pair_code, origin_of};
use crate::pair::pair_policy::require_secure_server;

pub const COMPUTER_ONLY: &str =
    "This link is for this computer only. On your Mac, open Settings → Pair a phone.";

#[derive(Debug, PartialEq, Eq)]
pub struct PairTarget {
    pub origin: String,
    pub url: Url,
    pub carries_credential: bool,
}

fn inner_link(text: &str) -> Result<String, CoreError> {
    let trimmed = text.trim();

    let lower = trimmed.to_ascii_lowercase();

    if !(lower.starts_with("markhor://") || lower.starts_with("zenro://")) {
        return Ok(trimmed.to_owned());
    }

    let url = Url::parse(trimmed).map_err(|_| CoreError::invalid("not a link"))?;

    if url.host_str() != Some("pair") {
        return Err(CoreError::invalid("only markhor://pair links open here"));
    }

    url.query_pairs()
        .find(|(key, _)| key == "link")
        .map(|(_, value)| value.into_owned())
        .ok_or_else(|| CoreError::invalid("the link has no server address"))
}

pub fn parse_pair_target(text: &str, allow_loopback_http: bool) -> Result<PairTarget, CoreError> {
    let link = inner_link(text)?;

    if has_owner_token(&link) {
        return Err(CoreError::invalid(COMPUTER_ONLY));
    }

    let origin = origin_of(&link)?;
    let root = Url::parse(&origin).map_err(|_| CoreError::invalid("Invalid server address."))?;

    require_secure_server(&root, allow_loopback_http)?;

    let carries_credential = has_pair_code(&link);
    let url = if carries_credential {
        Url::parse(&link).map_err(|_| CoreError::invalid("the pairing link is not a URL"))?
    } else {
        Url::parse(&format!("{origin}/"))
            .map_err(|_| CoreError::invalid("Invalid server address."))?
    };

    Ok(PairTarget {
        origin,
        url,
        carries_credential,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Result<PairTarget, CoreError> {
        parse_pair_target(text, false)
    }

    #[test]
    fn a_pasted_pair_link_keeps_its_code() {
        let target = parse(" https://mac.tail.ts.net/#pair=ab12 ").unwrap();

        assert_eq!(target.origin, "https://mac.tail.ts.net");
        assert!(target.carries_credential);
        assert_eq!(target.url.fragment(), Some("pair=ab12"));
    }

    #[test]
    fn a_bare_address_opens_the_server_root() {
        let target = parse_pair_target("http://127.0.0.1:8787/some/path", true).unwrap();

        assert!(!target.carries_credential);
        assert_eq!(target.url.path(), "/");
    }

    #[test]
    fn the_deep_link_wraps_a_server_link() {
        let wrapped = "markhor://pair?link=https%3A%2F%2Fmac.ts.net%2F%23pair%3Dabc";
        let target = parse(wrapped).unwrap();

        assert_eq!(target.origin, "https://mac.ts.net");
        assert!(target.carries_credential);
    }

    #[test]
    fn the_old_zenro_deep_link_still_wraps_a_server_link() {
        let wrapped = "zenro://pair?link=https%3A%2F%2Fmac.ts.net%2F%23pair%3Dabc";
        let target = parse(wrapped).unwrap();

        assert_eq!(target.origin, "https://mac.ts.net");
        assert!(target.carries_credential);
    }

    #[test]
    fn cleartext_servers_are_refused_in_release() {
        for link in [
            "http://mac.ts.net/#pair=x",
            "http://100.1.2.3/#pair=x",
            "http://127.0.0.1/#pair=x",
        ] {
            assert!(parse(link).is_err(), "{link}");
        }
    }

    #[test]
    fn other_schemes_and_hosts_are_refused() {
        for text in [
            "markhor://chat/x",
            "markhor://pair",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "https://user:pw@host.example/",
            "garbage",
        ] {
            assert!(parse(text).is_err(), "{text}");
        }
    }

    #[test]
    fn malformed_deep_links_never_echo_credentials() {
        for link in [
            "markhor://pair?link=BARE_SECRET",
            "markhor://pair?link=scheme%3ABARE_SECRET",
            "markhor://pair?link=https%3A%2F%2F%5BBARE_SECRET",
        ] {
            let error = parse(link).unwrap_err().to_string();

            assert!(!error.contains("BARE_SECRET"));
            assert!(!error.contains(link));
        }
    }

    #[test]
    fn a_direct_token_link_is_refused_and_the_token_never_appears() {
        for link in [
            "https://mac.ts.net/#token=OWNER_SECRET_1",
            "https://mac.ts.net/#pair=abc&token=OWNER_SECRET_1",
            "markhor://pair?link=https%3A%2F%2Fmac.ts.net%2F%23token%3DOWNER_SECRET_1",
            "http://127.0.0.1:7420/#token=OWNER_SECRET_1",
        ] {
            let error = parse_pair_target(link, true).unwrap_err();
            let CoreError::Invalid { reason } = &error else {
                panic!("expected Invalid for {link}");
            };

            assert_eq!(reason, COMPUTER_ONLY);
            assert!(!error.to_string().contains("OWNER_SECRET_1"));
        }
    }

    #[test]
    fn a_pair_code_link_still_works_beside_the_refusal() {
        assert!(
            parse("https://mac.ts.net/#pair=abc")
                .unwrap()
                .carries_credential
        );
    }
}
