use serde::{Deserialize, Serialize};
use url::Url;

/* both come from Zain; absent means off */
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct UpdaterSettings {
    pub endpoint: String,
    pub pubkey: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdaterReady {
    pub endpoint: Url,
    pub pubkey: String,
}

/* Ok(None): not set up, no request */
pub fn resolve(settings: Option<&UpdaterSettings>) -> Result<Option<UpdaterReady>, String> {
    let Some(settings) = settings else {
        return Ok(None);
    };
    let endpoint = settings.endpoint.trim();
    let pubkey = settings.pubkey.trim();

    if endpoint.is_empty() && pubkey.is_empty() {
        return Ok(None);
    }

    if endpoint.is_empty() || pubkey.is_empty() {
        return Err("updater needs both an endpoint and a public key".to_owned());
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

    fn set(endpoint: &str, pubkey: &str) -> UpdaterSettings {
        UpdaterSettings {
            endpoint: endpoint.to_owned(),
            pubkey: pubkey.to_owned(),
        }
    }

    #[test]
    fn missing_or_blank_settings_are_not_set_up() {
        assert_eq!(resolve(None), Ok(None));
        assert_eq!(resolve(Some(&set(" ", ""))), Ok(None));
    }

    #[test]
    fn half_set_is_refused() {
        assert!(resolve(Some(&set("https://example.com/u.json", ""))).is_err());
        assert!(resolve(Some(&set("", "key"))).is_err());
    }

    #[test]
    fn only_https_is_accepted() {
        for bad in [
            "http://example.com/u.json",
            "file:///tmp/u.json",
            "ftp://example.com/u",
            "not a url",
        ] {
            assert!(resolve(Some(&set(bad, "key"))).is_err(), "{bad}");
        }

        let ready = resolve(Some(&set(" https://example.com/u.json ", " key ")));

        assert_eq!(
            ready.map(|r| r.map(|r| r.pubkey)),
            Ok(Some("key".to_owned()))
        );
    }
}
