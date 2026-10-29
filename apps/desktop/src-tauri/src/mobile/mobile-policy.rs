use tauri::Url;

pub fn require_secure_server(url: &Url, debug: bool) -> Result<(), String> {
    let loopback = matches!(url.host_str(), Some("127.0.0.1" | "[::1]" | "localhost"));

    if url.scheme() == "https" || (debug && url.scheme() == "http" && loopback) {
        return Ok(());
    }

    Err("Mobile servers require HTTPS (debug simulator: HTTP loopback only).".to_owned())
}

/* android bundle origin is http://tauri.localhost */
fn is_bundle_origin(url: &Url, scheme: &str, host: &str) -> bool {
    url.scheme() == scheme
        && url.host_str() == Some(host)
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
}

#[cfg(target_os = "android")]
pub fn is_local(url: &Url) -> bool {
    is_bundle_origin(url, "http", "tauri.localhost")
}

#[cfg(not(target_os = "android"))]
pub fn is_local(url: &Url) -> bool {
    is_bundle_origin(url, "tauri", "localhost")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_servers_require_https_even_on_loopback() {
        for address in [
            "http://localhost",
            "http://127.0.0.1",
            "http://[::1]",
            "http://mac.ts.net",
        ] {
            assert!(require_secure_server(&Url::parse(address).unwrap(), false).is_err());
        }

        assert!(require_secure_server(&Url::parse("https://mac.ts.net").unwrap(), false).is_ok());
    }

    #[test]
    fn debug_http_is_only_for_exact_loopback_hosts() {
        for address in [
            "http://localhost:7420",
            "http://127.0.0.1:7420",
            "http://[::1]:7420",
        ] {
            assert!(require_secure_server(&Url::parse(address).unwrap(), true).is_ok());
        }

        for address in [
            "http://localhost.evil",
            "http://100.1.2.3",
            "http://tauri.localhost",
        ] {
            assert!(require_secure_server(&Url::parse(address).unwrap(), true).is_err());
        }
    }

    #[test]
    fn only_the_exact_android_bundle_origin_matches() {
        let bundle = |address: &str| {
            is_bundle_origin(&Url::parse(address).unwrap(), "http", "tauri.localhost")
        };

        assert!(bundle("http://tauri.localhost/index.html"));

        for address in [
            "https://tauri.localhost",
            "http://tauri.localhost:8080",
            "http://localhost",
            "http://tauri.localhost.evil",
            "http://user@tauri.localhost",
        ] {
            assert!(!bundle(address), "{address}");
        }
    }

    #[test]
    #[cfg(target_os = "android")]
    fn only_the_bundled_android_origin_is_local() {
        assert!(is_local(
            &Url::parse("http://tauri.localhost/index.html").unwrap()
        ));
        assert!(!is_local(&Url::parse("tauri://localhost").unwrap()));
        assert!(!is_local(&Url::parse("https://tauri.localhost").unwrap()));
    }

    #[test]
    #[cfg(not(target_os = "android"))]
    fn only_the_bundled_ios_origin_is_local() {
        assert!(is_local(
            &Url::parse("tauri://localhost/index.html").unwrap()
        ));

        for address in [
            "http://tauri.localhost",
            "https://tauri.localhost",
            "tauri://evil",
            "about:blank",
            "tauri://user@localhost",
            "tauri://localhost:80",
        ] {
            assert!(!is_local(&Url::parse(address).unwrap()), "{address}");
        }
    }
}
