use tauri::Url;

/* the page adopts #token= once, then keeps it in memory only */
pub fn seeded(url: &Url, token: &str) -> Url {
    let mut seeded = url.clone();
    let mut fragment = url::form_urlencoded::Serializer::new(String::new());

    fragment.append_pair("token", token);
    seeded.set_fragment(Some(&fragment.finish()));
    seeded
}

/* a reload has no fragment, so it needs the seed again */
pub fn needs_seed(url: &Url) -> bool {
    url.fragment().is_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(text: &str) -> Url {
        Url::parse(text).unwrap_or_else(|_| panic!("bad test url {text}"))
    }

    #[test]
    fn the_seed_keeps_path_and_query() {
        let result = seeded(&url("https://mac.ts.net/?c=abc"), "t k+1");

        assert_eq!(result.path(), "/");
        assert_eq!(result.query(), Some("c=abc"));
        assert_eq!(result.fragment(), Some("token=t+k%2B1"));
    }

    #[test]
    fn only_fragmentless_loads_need_a_seed() {
        assert!(needs_seed(&url("https://mac.ts.net/")));
        assert!(!needs_seed(&url("https://mac.ts.net/#pair=x")));
        assert!(!needs_seed(&url("https://mac.ts.net/#token=x")));
    }
}
