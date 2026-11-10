use std::net::IpAddr;

use reqwest::Url;
use reqwest::header::HeaderValue;

use crate::update::signing::{UpdateKey, baked_key};

const REPO: &str = "zainzafar90/markhor-releases";
const API_BASE: &str = "https://api.github.com/repos";
const WEB_BASE: &str = "https://github.com";
/* set by scripts/release/release.sh; absent = GitHub */
const BAKED_ADDRESS: Option<&str> = option_env!("MARKHOR_UPDATE_URL");

/* test hook: a local fake releases repo */
pub const OVERRIDE_VAR: &str = "MARKHOR_RELEASES_URL";

/* GitHub, or a base shaped alike */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseSource {
    base: Option<String>,
    key: Option<UpdateKey>,
}

impl ReleaseSource {
    pub fn github() -> Self {
        Self {
            base: None,
            key: None,
        }
    }

    pub fn from_process() -> Result<Self, String> {
        let source = match std::env::var(OVERRIDE_VAR).ok().filter(|v| !v.is_empty()) {
            Some(value) => from_override(Some(&value))?,
            None => from_address(BAKED_ADDRESS)?,
        };

        let key = baked_key()?;

        Ok(Self { key, ..source })
    }

    #[cfg(test)]
    pub fn with_key(self, key: UpdateKey) -> Self {
        Self {
            key: Some(key),
            ..self
        }
    }

    /* None: unsigned build, never installs */
    pub fn key(&self) -> Option<&UpdateKey> {
        self.key.as_ref()
    }

    pub fn latest_url(&self) -> String {
        match &self.base {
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
        match &self.base {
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

/* a host, and no login, query or fragment */
fn plain_url(value: &str, scheme: &str) -> Option<Url> {
    let url = Url::parse(value).ok()?;
    let plain = url.scheme() == scheme
        && url.host_str().is_some()
        && url.username().is_empty()
        && url.password().is_none()
        && url.query().is_none()
        && url.fragment().is_none();

    plain.then_some(url)
}

fn at(url: &Url) -> ReleaseSource {
    ReleaseSource {
        base: Some(url.as_str().trim_end_matches('/').to_owned()),
        key: None,
    }
}

/* loopback http only: a test hook */
pub fn from_override(value: Option<&str>) -> Result<ReleaseSource, String> {
    let Some(value) = value.filter(|value| !value.is_empty()) else {
        return Ok(ReleaseSource::github());
    };

    match plain_url(value, "http") {
        Some(url) if is_loopback(&url) => Ok(at(&url)),
        _ => Err(format!(
            "{OVERRIDE_VAR} must be a loopback http:// address, got {value}"
        )),
    }
}

pub fn from_address(value: Option<&str>) -> Result<ReleaseSource, String> {
    let Some(value) = value.filter(|value| !value.is_empty()) else {
        return Ok(ReleaseSource::github());
    };

    match plain_url(value, "https") {
        Some(url) => Ok(at(&url)),
        None => Err(format!(
            "MARKHOR_UPDATE_URL must be an https:// address, got {value}"
        )),
    }
}

#[cfg(test)]
#[path = "update-source-tests.rs"]
mod tests;
