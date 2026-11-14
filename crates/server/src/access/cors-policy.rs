use std::net::Ipv6Addr;
use std::time::Duration;

use axum::http::{HeaderName, HeaderValue, Method, header};
use tower_http::cors::{AllowOrigin, CorsLayer};

/* exact listed origins only; anything else gets nothing */
pub fn cors_layer(origins: &[HeaderValue]) -> CorsLayer {
    CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins.iter().cloned()))
        .allow_methods([Method::GET, Method::POST, Method::PUT])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            HeaderName::from_static("last-event-id"),
            HeaderName::from_static("dpop"),
            HeaderName::from_static("x-markhor-worktrees"),
        ])
        .expose_headers([header::RETRY_AFTER])
        .max_age(Duration::from_secs(600))
}

pub fn allowed_origins(dev: &[String], peer: &[String]) -> Result<Vec<HeaderValue>, String> {
    let dev = dev
        .iter()
        .map(|origin| parse_origin("--dev-origin", origin));

    let peer = peer
        .iter()
        .map(|origin| parse_origin("--peer-origin", origin));

    dev.chain(peer).collect()
}

/* browsers send lowercase hosts and omit default ports */
pub fn parse_origin(flag: &str, origin: &str) -> Result<HeaderValue, String> {
    let invalid = || {
        format!(
            "{flag} {origin} must be http(s)://host[:port]: lowercase, no path, no default port"
        )
    };

    let (scheme, rest) = origin.split_once("://").ok_or_else(invalid)?;

    let default_port = match scheme {
        "http" => "80",
        "https" => "443",
        _ => return Err(invalid()),
    };

    let (host, port) = split_host_port(rest).ok_or_else(invalid)?;

    if !is_valid_host(host) {
        return Err(invalid());
    }

    if let Some(port) = port
        && (!is_valid_port(port) || port == default_port)
    {
        return Err(invalid());
    }

    HeaderValue::from_str(origin).map_err(|error| format!("{flag} {origin}: {error}"))
}

fn split_host_port(rest: &str) -> Option<(&str, Option<&str>)> {
    let host_end = if rest.starts_with('[') {
        rest.find(']')? + 1
    } else {
        rest.find(':').unwrap_or(rest.len())
    };

    let (host, after) = rest.split_at(host_end);

    match after {
        "" => Some((host, None)),
        _ => after.strip_prefix(':').map(|port| (host, Some(port))),
    }
}

fn is_valid_host(host: &str) -> bool {
    if let Some(inner) = host.strip_prefix('[').and_then(|h| h.strip_suffix(']')) {
        return inner.parse::<Ipv6Addr>().is_ok() && !inner.contains(char::is_uppercase);
    }

    !host.is_empty() && host.split('.').all(is_valid_label)
}

fn is_valid_label(label: &str) -> bool {
    let allowed = label
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');

    !label.is_empty()
        && label.len() <= 63
        && allowed
        && !label.starts_with('-')
        && !label.ends_with('-')
}

fn is_valid_port(port: &str) -> bool {
    let digits = !port.is_empty() && port.len() <= 5 && port.chars().all(|c| c.is_ascii_digit());

    digits && port.parse::<u16>().is_ok_and(|number| number > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn accepts(origin: &str) -> bool {
        parse_origin("--peer-origin", origin).is_ok()
    }

    #[test]
    fn origins_must_be_exact_scheme_host_port() {
        for good in [
            "http://localhost:5173",
            "https://markhor-vps.tail1234.ts.net",
            "http://100.101.102.103:7420",
            "http://[fd7a:115c:a1e0::1]:7420",
        ] {
            assert!(accepts(good), "{good}");
        }

        for bad in [
            "null",
            "file://",
            "http://localhost:5173/",
            "https://host/path",
            "localhost:5173",
            "ftp://host",
            "http://*",
            "https://*.ts.net",
            "http://",
            "http://host:",
            "http://host:0",
            "http://host:65536",
            "http://host:+80",
            "http://host:80",
            "https://host:443",
            "http://Host",
            "http://user@host",
            "http://host?x",
            "http://host#x",
            "http://-host",
            "http://a..b",
            "http://[::1",
            "http://[zz::1]",
            "http://host:1:2",
            " http://host",
        ] {
            assert!(!accepts(bad), "{bad}");
        }
    }

    #[test]
    fn errors_name_the_flag_and_both_lists_merge() {
        let dev = vec!["http://localhost:5173".to_owned()];
        let peer = vec!["https://mac.tail1234.ts.net".to_owned()];
        let merged = allowed_origins(&dev, &peer).unwrap();

        assert_eq!(merged.len(), 2);
        assert_eq!(merged[1], "https://mac.tail1234.ts.net");

        let error = allowed_origins(&dev, &["https://x/".to_owned()]).unwrap_err();

        assert!(error.starts_with("--peer-origin https://x/"), "{error}");
    }
}
