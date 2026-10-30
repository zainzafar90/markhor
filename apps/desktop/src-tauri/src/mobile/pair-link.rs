use tauri::Url;

use crate::mobile::policy::require_secure_server;
use crate::server::origin::{chat_url, has_pair_token, origin_of};

/* where a pasted or deep link sends the app */
#[derive(Debug, PartialEq, Eq)]
pub struct PairTarget {
    pub origin: String,
    pub url: Url,
    pub carries_credential: bool,
}

/* markhor://pair?link=<encoded server link> unwraps to the link */
fn inner_link(text: &str) -> Result<String, String> {
    let trimmed = text.trim();

    let lower = trimmed.to_ascii_lowercase();

    if !(lower.starts_with("markhor://") || lower.starts_with("zenro://")) {
        return Ok(trimmed.to_owned());
    }

    let url = Url::parse(trimmed).map_err(|_| "not a link".to_owned())?;

    if url.host_str() != Some("pair") {
        return Err("only markhor://pair links open here".to_owned());
    }

    url.query_pairs()
        .find(|(key, _)| key == "link")
        .map(|(_, value)| value.into_owned())
        .ok_or_else(|| "the link has no server address".to_owned())
}

pub fn parse_pair_target(text: &str) -> Result<PairTarget, String> {
    let link = inner_link(text)?;
    let origin = origin_of(&link)?;

    require_secure_server(
        &Url::parse(&origin).map_err(|_| "Invalid server address.")?,
        cfg!(debug_assertions),
    )?;
    let carries_credential = has_pair_token(&link);
    let url = if carries_credential {
        Url::parse(&link).map_err(|_| "the pairing link is not a URL".to_owned())?
    } else {
        chat_url(&origin, None)?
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

    #[test]
    fn a_pasted_pair_link_keeps_its_code() {
        let target = parse_pair_target(" https://mac.tail.ts.net/#pair=ab12 ");

        assert!(target.is_ok_and(|t| {
            t.origin == "https://mac.tail.ts.net"
                && t.carries_credential
                && t.url.fragment() == Some("pair=ab12")
        }));
    }

    #[test]
    fn a_bare_address_opens_the_server_root() {
        let target = parse_pair_target("http://127.0.0.1:8787/some/path");

        assert!(target.is_ok_and(|t| !t.carries_credential && t.url.path() == "/"));
    }

    #[test]
    fn the_deep_link_wraps_a_server_link() {
        let wrapped = "markhor://pair?link=https%3A%2F%2Fmac.ts.net%2F%23token%3Dabc";
        let target = parse_pair_target(wrapped);

        assert!(target.is_ok_and(|t| t.origin == "https://mac.ts.net" && t.carries_credential));
    }

    #[test]
    fn the_old_zenro_deep_link_still_wraps_a_server_link() {
        let wrapped = "zenro://pair?link=https%3A%2F%2Fmac.ts.net%2F%23token%3Dabc";
        let target = parse_pair_target(wrapped);

        assert!(target.is_ok_and(|t| t.origin == "https://mac.ts.net" && t.carries_credential));
    }

    #[test]
    fn mobile_refuses_cleartext_servers() {
        for link in [
            "http://mac.ts.net/#pair=x",
            "http://100.1.2.3/#token=x",
            "http://tauri.localhost/",
        ] {
            assert!(parse_pair_target(link).is_err(), "{link}");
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
            assert!(parse_pair_target(text).is_err(), "{text}");
        }
    }

    #[test]
    fn malformed_deep_links_never_echo_credentials() {
        for link in [
            "markhor://pair?link=BARE_SECRET",
            "markhor://pair?link=scheme%3ABARE_SECRET",
            "markhor://pair?link=https%3A%2F%2F%5BBARE_SECRET",
        ] {
            let error = parse_pair_target(link).unwrap_err();

            assert!(!error.contains("BARE_SECRET"));
            assert!(!error.contains(link));
        }
    }
}
