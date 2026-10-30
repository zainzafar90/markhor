use url::Url;

use crate::ffi::ffi_error::CoreError;

pub fn origin_of(text: &str) -> Result<String, CoreError> {
    let url = Url::parse(text.trim()).map_err(|_| CoreError::invalid("Invalid server URL."))?;

    if !matches!(url.scheme(), "http" | "https") {
        return Err(CoreError::invalid(
            "Server URL must start with http:// or https://.",
        ));
    }

    if url.host_str().is_none() || !url.username().is_empty() || url.password().is_some() {
        return Err(CoreError::Invalid {
            reason: format!("{} needs a host and no user name", shown(&url)),
        });
    }

    Ok(url.origin().ascii_serialization())
}

fn shown(url: &Url) -> String {
    url.origin().ascii_serialization()
}

pub fn has_pair_code(text: &str) -> bool {
    fragment_keys(text)
        .iter()
        .any(|(key, value)| key == "pair" && !value.trim().is_empty())
}

pub fn has_owner_token(text: &str) -> bool {
    fragment_keys(text).iter().any(|(key, _)| key == "token")
}

fn fragment_keys(text: &str) -> Vec<(String, String)> {
    let Some(url) = Url::parse(text.trim()).ok() else {
        return Vec::new();
    };

    url::form_urlencoded::parse(url.fragment().unwrap_or_default().as_bytes())
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_the_origin() {
        assert_eq!(
            origin_of("http://127.0.0.1:7420/").unwrap(),
            "http://127.0.0.1:7420"
        );
        assert_eq!(
            origin_of(" https://markhor.tail.ts.net/x?y#token=abc ").unwrap(),
            "https://markhor.tail.ts.net"
        );
        assert_eq!(origin_of("http://[::1]:80").unwrap(), "http://[::1]");
    }

    #[test]
    fn rejects_other_schemes_users_and_hides_tokens() {
        assert!(origin_of("file:///tmp").is_err());
        assert!(origin_of("http://me:pw@host").is_err());

        let error = origin_of("nope#token=secret").unwrap_err().to_string();

        assert!(!error.contains("secret"));
    }

    #[test]
    fn finds_a_credential_in_any_fragment_position() {
        assert!(has_pair_code("https://a.test/#pair=x"));
        assert!(has_pair_code("https://a.test/#a=1&pair=x"));
        assert!(!has_pair_code("https://a.test/#pair="));
        assert!(!has_pair_code("https://a.test/#token=x"));
        assert!(!has_pair_code("garbage"));
        assert!(has_owner_token("https://a.test/#a=1&token=x"));
        assert!(!has_owner_token("https://a.test/?token=x"));
    }
}
