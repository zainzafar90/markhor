use std::net::IpAddr;

use reqwest::Url;
use reqwest::header::HeaderValue;

const REPO: &str = "zainzafar90/markhor-releases";
const API_BASE: &str = "https://api.github.com/repos";
const WEB_BASE: &str = "https://github.com";

/* test hook: a local fake releases repo */
pub const OVERRIDE_VAR: &str = "MARKHOR_RELEASES_URL";

/* GitHub, or a loopback fake shaped alike */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseSource {
    fake: Option<String>,
}

impl ReleaseSource {
    pub fn github() -> Self {
        Self { fake: None }
    }

    pub fn from_process() -> Result<Self, String> {
        from_override(std::env::var(OVERRIDE_VAR).ok().as_deref())
    }

    pub fn latest_url(&self) -> String {
        match &self.fake {
            Some(base) => format!("{base}/releases/latest"),
            None => format!("{API_BASE}/{REPO}/releases/latest"),
        }
    }

    /* asset is one of our fixed names */
    pub fn download_url(&self, asset: &str) -> String {
        format!("{}/releases/latest/download/{asset}", self.web_base())
    }

    /* tag must have passed parse_release */
    pub fn notes_url(&self, tag: &str) -> String {
        format!("{}/releases/tag/{tag}", self.web_base())
    }

    fn web_base(&self) -> String {
        match &self.fake {
            Some(base) => base.clone(),
            None => format!("{WEB_BASE}/{REPO}"),
        }
    }
}

/* GitHub refuses requests without one */
pub fn user_agent(current: &str) -> HeaderValue {
    HeaderValue::from_str(&format!("markhor/{current}"))
        .unwrap_or_else(|_| HeaderValue::from_static("markhor"))
}

fn is_loopback(url: &Url) -> bool {
    let Some(host) = url.host_str() else {
        return false;
    };
    let bare = host.trim_start_matches('[').trim_end_matches(']');

    host == "localhost" || bare.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

/* loopback http only: production never leaves the repo */
pub fn from_override(value: Option<&str>) -> Result<ReleaseSource, String> {
    let Some(value) = value.filter(|value| !value.is_empty()) else {
        return Ok(ReleaseSource::github());
    };
    let refuse = || format!("{OVERRIDE_VAR} must be a loopback http:// address, got {value}");
    let url = Url::parse(value).map_err(|_| refuse())?;
    let plain = url.username().is_empty()
        && url.password().is_none()
        && url.query().is_none()
        && url.fragment().is_none();

    if url.scheme() != "http" || !is_loopback(&url) || !plain {
        return Err(refuse());
    }

    Ok(ReleaseSource {
        fake: Some(url.as_str().trim_end_matches('/').to_owned()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_an_override_everything_comes_from_the_releases_repo() {
        let source = from_override(None).unwrap();

        assert_eq!(source, from_override(Some("")).unwrap());
        assert_eq!(
            source.latest_url(),
            "https://api.github.com/repos/zainzafar90/markhor-releases/releases/latest"
        );
        assert_eq!(
            source.download_url("markhor-linux-x86_64.tar.gz"),
            "https://github.com/zainzafar90/markhor-releases/releases/latest/download/markhor-linux-x86_64.tar.gz"
        );
        assert_eq!(
            source.notes_url("v0.2.0"),
            "https://github.com/zainzafar90/markhor-releases/releases/tag/v0.2.0"
        );
    }

    #[test]
    fn a_loopback_fake_serves_the_same_layout() {
        let source = from_override(Some("http://127.0.0.1:8765/")).unwrap();

        assert_eq!(source.latest_url(), "http://127.0.0.1:8765/releases/latest");
        assert_eq!(
            source.download_url("a.tar.gz"),
            "http://127.0.0.1:8765/releases/latest/download/a.tar.gz"
        );
        assert!(from_override(Some("http://localhost:9000")).is_ok());
        assert!(from_override(Some("http://[::1]:9000")).is_ok());
    }

    #[test]
    fn any_other_override_is_refused() {
        for value in [
            "https://127.0.0.1:8765",
            "http://example.com",
            "http://10.0.0.5:8765",
            "http://user:pw@127.0.0.1:8765",
            "http://127.0.0.1:8765/?x=1",
            "not a url",
        ] {
            assert!(from_override(Some(value)).is_err(), "{value}");
        }
    }
}
