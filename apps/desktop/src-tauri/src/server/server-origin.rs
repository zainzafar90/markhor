use tauri::Url;

/* scheme://host[:port] only; tokens never travel here */
pub fn origin_of(text: &str) -> Result<String, String> {
    let url = Url::parse(text.trim()).map_err(|_| format!("{} is not a URL", shown(text)))?;

    if !matches!(url.scheme(), "http" | "https") {
        return Err(format!(
            "{} must start with http:// or https://",
            shown(text)
        ));
    }

    if url.host_str().is_none() || !url.username().is_empty() || url.password().is_some() {
        return Err(format!("{} needs a host and no user name", shown(text)));
    }

    Ok(url.origin().ascii_serialization())
}

/* a pair link carries #token=; never echo it */
fn shown(text: &str) -> &str {
    text.split('#').next().unwrap_or_default()
}

pub fn has_pair_token(text: &str) -> bool {
    Url::parse(text.trim())
        .ok()
        .and_then(|url| {
            url.fragment()
                .map(|fragment| fragment.starts_with("token=") || fragment.starts_with("pair="))
        })
        .unwrap_or(false)
}

/* the server URL plus an optional open chat */
pub fn chat_url(origin: &str, chat: Option<&str>) -> Result<Url, String> {
    let text = match chat {
        Some(id) => format!("{origin}/?c={id}"),
        None => format!("{origin}/"),
    };

    Url::parse(&text).map_err(|error| format!("bad server URL {origin}: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_the_origin() {
        assert_eq!(
            origin_of("http://127.0.0.1:7420/"),
            Ok("http://127.0.0.1:7420".to_owned())
        );
        assert_eq!(
            origin_of(" https://zenro.tail.ts.net/x?y#token=abc "),
            Ok("https://zenro.tail.ts.net".to_owned())
        );
        assert_eq!(origin_of("http://[::1]:80"), Ok("http://[::1]".to_owned()));
    }

    #[test]
    fn rejects_other_schemes_users_and_hides_tokens() {
        assert!(origin_of("file:///tmp").is_err());
        assert!(origin_of("http://me:pw@host").is_err());

        let error = origin_of("nope#token=secret").err().unwrap_or_default();

        assert!(!error.contains("secret"));
    }

    #[test]
    fn spots_pair_links() {
        assert!(has_pair_token("http://100.1.2.3:7420/#token=abc"));
        assert!(!has_pair_token("http://100.1.2.3:7420/"));
    }

    #[test]
    fn spots_one_use_code_links_because_zenro_pair_prints_them() {
        assert!(has_pair_token("https://box.ts.net/#pair=c0de"));
        assert!(!has_pair_token("https://box.ts.net/#paired=c0de"));
    }
}
