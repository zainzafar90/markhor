/* minted name is frozen; both spellings never reach a dev server */
const PREFIX: &str = "__zenro";
const LEGACY_PREFIX: &str = "__markhor";
pub const SESSION_SECS: u64 = 12 * 60 * 60;

pub fn slot_cookie_name(gateway_port: u16) -> String {
    format!("{PREFIX}_pv_{gateway_port}")
}

fn has_prefix(name: &str, prefix: &str) -> bool {
    name.get(..prefix.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(prefix))
}

fn is_markhor_name(name: &str) -> bool {
    let name = name.trim();

    has_prefix(name, PREFIX) || has_prefix(name, LEGACY_PREFIX)
}

pub fn cookie_value(headers: &[&str], name: &str) -> Option<String> {
    headers
        .iter()
        .flat_map(|header| header.split(';'))
        .filter_map(|pair| pair.split_once('='))
        .find(|(key, _)| key.trim() == name)
        .map(|(_, value)| value.trim().to_owned())
}

pub fn without_markhor_cookies(headers: &[&str]) -> Option<String> {
    let kept: Vec<&str> = headers
        .iter()
        .flat_map(|header| header.split(';'))
        .map(str::trim)
        .filter(|pair| !pair.is_empty())
        .filter(|pair| !is_markhor_name(pair.split('=').next().unwrap_or_default()))
        .collect();

    (!kept.is_empty()).then(|| kept.join("; "))
}

pub fn session_cookie(name: &str, value: &str) -> String {
    format!("{name}={value}; Path=/; HttpOnly; SameSite=Strict; Max-Age={SESSION_SECS}")
}

/* pages cannot set markhor cookies */
pub fn is_markhor_set_cookie(set_cookie: &str) -> bool {
    is_markhor_name(set_cookie.split('=').next().unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_spellings_are_stripped_and_reserved_but_only_zenro_is_minted() {
        let kept =
            without_markhor_cookies(&["a=1; __zenro_pv_9=tok; __ZENRO_x=1; __markhor_pv_9=t"]);

        assert_eq!(kept.as_deref(), Some("a=1"));
        assert_eq!(slot_cookie_name(41233), "__zenro_pv_41233");
        assert!(is_markhor_set_cookie("__markhor_pv_9=forged; Path=/"));
        assert!(is_markhor_set_cookie("__zenro_pv_9=forged; Path=/"));
        assert!(!is_markhor_set_cookie("zenro=1"));
    }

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
    fn markhor_cookies_never_reach_the_dev_server_but_its_own_do() {
        let kept =
            without_markhor_cookies(&["theme=dark; __zenro_pv_9=tok", "__MARKHOR_x=1; id=7"]);

        assert_eq!(kept.as_deref(), Some("theme=dark; id=7"));
    }

    #[test]
    fn a_request_with_only_markhor_cookies_forwards_no_cookie_header() {
        assert_eq!(without_markhor_cookies(&["__zenro_pv_9=tok"]), None);
        assert_eq!(without_markhor_cookies(&[]), None);
    }

    #[test]
    fn a_cookie_value_that_merely_contains_the_prefix_is_kept() {
        let kept = without_markhor_cookies(&["note=__markhor; other=1"]);

        assert_eq!(kept.as_deref(), Some("note=__markhor; other=1"));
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
    fn upstream_cookies_named_for_markhor_are_recognised_whatever_the_case() {
        for name in ["__zenro_pv_9=x; Path=/", "__MARKHOR_any=1", " __Markhor=1"] {
            assert!(is_markhor_set_cookie(name), "{name}");
        }

        for name in ["session=1", "x=__markhor", "markhor=1", "_markhor=1"] {
            assert!(!is_markhor_set_cookie(name), "{name}");
        }
    }
}
