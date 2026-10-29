use url::Url;

use crate::ffi::ffi_error::CoreError;

pub fn require_secure_server(url: &Url, allow_loopback_http: bool) -> Result<(), CoreError> {
    require_in_build(url, allow_loopback_http, cfg!(debug_assertions))
}

pub fn require_in_build(
    url: &Url,
    allow_loopback_http: bool,
    debug_build: bool,
) -> Result<(), CoreError> {
    let allow_loopback_http = allow_loopback_http && debug_build;
    let loopback = matches!(url.host_str(), Some("127.0.0.1" | "[::1]" | "localhost"));

    if url.scheme() == "https" || (allow_loopback_http && url.scheme() == "http" && loopback) {
        return Ok(());
    }

    Err(CoreError::invalid(
        "Servers require HTTPS (debug builds: HTTP loopback only).",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn allowed(address: &str, loopback_http: bool) -> bool {
        let url = Url::parse(address).unwrap();

        require_secure_server(&url, loopback_http).is_ok()
    }

    #[test]
    fn release_servers_require_https_even_on_loopback() {
        for address in [
            "http://localhost",
            "http://127.0.0.1",
            "http://[::1]",
            "http://mac.ts.net",
        ] {
            assert!(!allowed(address, false), "{address}");
        }

        assert!(allowed("https://mac.ts.net", false));
    }

    #[test]
    fn a_release_build_refuses_http_whatever_the_flag_says() {
        for address in ["http://127.0.0.1:7420", "http://localhost", "http://[::1]"] {
            let url = Url::parse(address).unwrap();

            assert!(require_in_build(&url, true, false).is_err(), "{address}");
            assert!(require_in_build(&url, true, true).is_ok(), "{address}");
            assert!(require_in_build(&url, false, true).is_err(), "{address}");
        }

        let secure = Url::parse("https://mac.ts.net").unwrap();

        assert!(require_in_build(&secure, false, false).is_ok());
    }

    #[test]
    fn debug_http_is_only_for_exact_loopback_hosts() {
        for address in [
            "http://localhost:7420",
            "http://127.0.0.1:7420",
            "http://[::1]:7420",
        ] {
            assert!(allowed(address, true), "{address}");
        }

        for address in [
            "http://localhost.evil",
            "http://100.1.2.3",
            "http://tauri.localhost",
        ] {
            assert!(!allowed(address, true), "{address}");
        }
    }
}
