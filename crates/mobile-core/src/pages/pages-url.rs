use url::Url;

use crate::ffi::ffi_error::CoreError;

const PAGE_PREFIX: &str = "/page/";

fn refused() -> CoreError {
    CoreError::invalid("the page link is not valid")
}

fn plain_route(reply_url: &str) -> bool {
    reply_url.starts_with(PAGE_PREFIX) && !reply_url.contains(['\\', '\0', '\r', '\n', '#'])
}

/* only the paired origin plus the reply's /page/ path */
pub fn page_absolute_url(origin: &str, reply_url: &str) -> Result<String, CoreError> {
    if !plain_route(reply_url) {
        return Err(refused());
    }

    let base = Url::parse(origin).map_err(|_| refused())?;

    if !matches!(base.scheme(), "http" | "https") || base.host_str().is_none() {
        return Err(refused());
    }

    let root = base.origin().ascii_serialization();
    let joined = Url::parse(&format!("{root}{reply_url}")).map_err(|_| refused())?;
    let stays = joined.origin() == base.origin()
        && joined.path().starts_with(PAGE_PREFIX)
        && joined.path() != PAGE_PREFIX;

    if !stays {
        return Err(refused());
    }

    Ok(joined.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORIGIN: &str = "https://mac.tail.ts.net";

    #[test]
    fn a_relative_page_url_joins_the_origin() {
        assert_eq!(
            page_absolute_url(ORIGIN, "/page/abc_123").unwrap(),
            "https://mac.tail.ts.net/page/abc_123"
        );
    }

    #[test]
    fn a_port_and_http_loopback_origin_is_kept() {
        assert_eq!(
            page_absolute_url("http://127.0.0.1:7420", "/page/x").unwrap(),
            "http://127.0.0.1:7420/page/x"
        );
    }

    #[test]
    fn an_absolute_or_foreign_reply_url_is_refused() {
        for url in [
            "https://evil.test/page/x",
            "//evil.test/page/x",
            "https://mac.tail.ts.net/page/x",
            "/\\evil.test/page/x",
            "page/x",
            "javascript:alert(1)",
            "",
        ] {
            assert!(page_absolute_url(ORIGIN, url).is_err(), "{url}");
        }
    }

    #[test]
    fn a_path_that_leaves_the_page_route_is_refused() {
        for url in [
            "/page/../v1/environment",
            "/page/%2e%2e/v1/x",
            "/v1/conversations",
            "/page/",
            "/pages/x",
            "/page/x#frag",
            "/page/a\nb",
        ] {
            assert!(page_absolute_url(ORIGIN, url).is_err(), "{url}");
        }
    }

    #[test]
    fn a_bad_origin_is_refused() {
        for origin in ["", "ftp://mac.test", "not a url", "file:///etc"] {
            assert!(page_absolute_url(origin, "/page/x").is_err(), "{origin}");
        }
    }
}
