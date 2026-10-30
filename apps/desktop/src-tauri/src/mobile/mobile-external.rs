use tauri::Url;

pub fn has_credential_fragment(url: &Url) -> bool {
    url.fragment().is_some_and(|fragment| {
        url::form_urlencoded::parse(fragment.as_bytes())
            .any(|(key, _)| matches!(key.as_ref(), "pair" | "token"))
    })
}

pub fn external_url(mut url: Url) -> Result<Url, &'static str> {
    if has_credential_fragment(&url) {
        url.set_fragment(None);
        return Err("credential fragment refused");
    }

    if !matches!(url.scheme(), "http" | "https" | "mailto")
        || !url.username().is_empty()
        || url.password().is_some()
        || url
            .query_pairs()
            .any(|(key, _)| matches!(key.as_ref(), "pair" | "token" | "link"))
    {
        return Err("external link refused");
    }

    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credentials_never_reach_an_external_opener() {
        for address in [
            "https://old.test/#pair=one-use",
            "https://other.test/#x=1&token=bearer",
            "https://other.test/#%74oken=bearer",
            "https://other.test/#pair=",
            "mailto:person@example.test#token=bearer",
            "https://other.test/?token=bearer",
            "https://user:password@other.test/",
            "markhor://pair?link=bare-secret",
        ] {
            assert!(external_url(Url::parse(address).unwrap()).is_err());
        }
    }

    #[test]
    fn ordinary_web_and_mail_links_keep_their_destination() {
        for address in [
            "https://docs.test/guide#section",
            "http://docs.test/",
            "mailto:person@example.test",
        ] {
            let url = Url::parse(address).unwrap();

            assert_eq!(external_url(url.clone()), Ok(url));
        }
    }
}
