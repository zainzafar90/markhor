use url::Url;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdaterReady {
    pub endpoint: Url,
    pub pubkey: String,
}

/* baked at build; nothing at run time can change them */
pub fn baked() -> Result<Option<UpdaterReady>, String> {
    resolve(
        option_env!("MARKHOR_DESKTOP_UPDATE_URL").unwrap_or_default(),
        option_env!("MARKHOR_DESKTOP_UPDATE_KEY").unwrap_or_default(),
    )
}

/* Ok(None): not set up, no request */
pub fn resolve(endpoint: &str, pubkey: &str) -> Result<Option<UpdaterReady>, String> {
    let endpoint = endpoint.trim();
    let pubkey = pubkey.trim();

    if endpoint.is_empty() && pubkey.is_empty() {
        return Ok(None);
    }

    if endpoint.is_empty() || pubkey.is_empty() {
        return Err("updater needs both an address and a key".to_owned());
    }

    let endpoint =
        Url::parse(endpoint).map_err(|_| "updater endpoint is not a valid URL".to_owned())?;

    if endpoint.scheme() != "https" || endpoint.host_str().is_none() {
        return Err("updater endpoint must be an https address".to_owned());
    }

    Ok(Some(UpdaterReady {
        endpoint,
        pubkey: pubkey.to_owned(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_baked_is_not_set_up() {
        assert_eq!(resolve("", ""), Ok(None));
        assert_eq!(resolve(" ", " "), Ok(None));
    }

    #[test]
    fn half_set_is_refused() {
        assert!(resolve("https://example.com/u.json", "").is_err());
        assert!(resolve("", "key").is_err());
    }

    #[test]
    fn only_https_is_accepted() {
        for bad in [
            "http://example.com/u.json",
            "file:///tmp/u.json",
            "ftp://example.com/u",
            "not a url",
        ] {
            assert!(resolve(bad, "key").is_err(), "{bad}");
        }

        let ready = resolve(" https://example.com/u.json ", " key ");

        assert_eq!(
            ready.map(|r| r.map(|r| r.pubkey)),
            Ok(Some("key".to_owned()))
        );
    }
}
