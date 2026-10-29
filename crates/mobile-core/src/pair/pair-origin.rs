use url::Url;

use crate::ffi::ffi_error::CoreError;

/* scheme://host[:port] only; tokens never travel here */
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

/* errors and logs never carry secrets */
fn shown(url: &Url) -> String {
    url.origin().ascii_serialization()
}

/* fragment keys in any order */
pub fn has_pair_token(text: &str) -> bool {
    Url::parse(text.trim())
        .ok()
        .and_then(|url| url.fragment().map(fragment_has_credential))
        .unwrap_or(false)
}

fn fragment_has_credential(fragment: &str) -> bool {
    fragment.split('&').any(|part| {
        part.split_once('=')
            .is_some_and(|(key, value)| matches!(key, "token" | "pair") && !value.trim().is_empty())
    })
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
            origin_of(" https://zenro.tail.ts.net/x?y#token=abc ").unwrap(),
            "https://zenro.tail.ts.net"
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
        assert!(has_pair_token("https://a.test/#pair=x"));
        assert!(has_pair_token("https://a.test/#a=1&token=x"));
        assert!(!has_pair_token("https://a.test/#pair="));
        assert!(!has_pair_token("https://a.test/?token=x"));
        assert!(!has_pair_token("garbage"));
    }
}
