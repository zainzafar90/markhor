/* every Zenro cookie starts here; none reach a dev server */
const PREFIX: &str = "__zenro";
pub const SESSION_SECS: u64 = 12 * 60 * 60;

pub fn slot_cookie_name(gateway_port: u16) -> String {
    format!("{PREFIX}_pv_{gateway_port}")
}

fn is_zenro_name(name: &str) -> bool {
    name.trim()
        .get(..PREFIX.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(PREFIX))
}

/* exact name only: slot 41233 never matches 412330 */
pub fn cookie_value(headers: &[&str], name: &str) -> Option<String> {
    headers
        .iter()
        .flat_map(|header| header.split(';'))
        .filter_map(|pair| pair.split_once('='))
        .find(|(key, _)| key.trim() == name)
        .map(|(_, value)| value.trim().to_owned())
}

/* what the dev server may see; None when nothing is left */
pub fn without_zenro_cookies(headers: &[&str]) -> Option<String> {
    let kept: Vec<&str> = headers
        .iter()
        .flat_map(|header| header.split(';'))
        .map(str::trim)
        .filter(|pair| !pair.is_empty())
        .filter(|pair| !is_zenro_name(pair.split('=').next().unwrap_or_default()))
        .collect();

    (!kept.is_empty()).then(|| kept.join("; "))
}

pub fn session_cookie(name: &str, value: &str) -> String {
    format!("{name}={value}; Path=/; HttpOnly; SameSite=Strict; Max-Age={SESSION_SECS}")
}

/* a previewed page must not set or clear Zenro's own cookies */
pub fn is_zenro_set_cookie(set_cookie: &str) -> bool {
    is_zenro_name(set_cookie.split('=').next().unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slot_cookie_is_found_by_exact_name_not_by_prefix() {
        let header = "a=1; __zenro_pv_412330=other; __zenro_pv_41233=mine";

        assert_eq!(
            cookie_value(&[header], "__zenro_pv_41233").as_deref(),
            Some("mine")
        );
        assert_eq!(cookie_value(&[header], "__zenro_pv_4123"), None);
    }

    #[test]
    fn the_cookie_is_found_across_several_cookie_headers() {
        let found = cookie_value(&["a=1", "__zenro_pv_9=tok"], "__zenro_pv_9");

        assert_eq!(found.as_deref(), Some("tok"));
    }

    #[test]
    fn zenro_cookies_never_reach_the_dev_server_but_its_own_do() {
        let kept = without_zenro_cookies(&["theme=dark; __zenro_pv_9=tok", "__ZENRO_x=1; id=7"]);

        assert_eq!(kept.as_deref(), Some("theme=dark; id=7"));
    }

    #[test]
    fn a_request_with_only_zenro_cookies_forwards_no_cookie_header() {
        assert_eq!(without_zenro_cookies(&["__zenro_pv_9=tok"]), None);
        assert_eq!(without_zenro_cookies(&[]), None);
    }

    #[test]
    fn a_cookie_value_that_merely_contains_the_prefix_is_kept() {
        let kept = without_zenro_cookies(&["note=__zenro; other=1"]);

        assert_eq!(kept.as_deref(), Some("note=__zenro; other=1"));
    }

    #[test]
    fn the_slot_cookie_is_http_only_strict_and_host_only() {
        let cookie = session_cookie("__zenro_pv_9", "tok");

        assert!(cookie.starts_with("__zenro_pv_9=tok;"));
        assert!(cookie.contains("; HttpOnly"));
        assert!(cookie.contains("; SameSite=Strict"));
        assert!(cookie.contains("; Max-Age=43200"));
        assert!(!cookie.contains("Domain"));
    }

    #[test]
    fn upstream_cookies_named_for_zenro_are_recognised_whatever_the_case() {
        for name in ["__zenro_pv_9=x; Path=/", "__ZENRO_any=1", " __Zenro=1"] {
            assert!(is_zenro_set_cookie(name), "{name}");
        }

        for name in ["session=1", "x=__zenro", "zenro=1", "_zenro=1"] {
            assert!(!is_zenro_set_cookie(name), "{name}");
        }
    }
}
