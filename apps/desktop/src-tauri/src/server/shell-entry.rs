use std::str::FromStr;

use tauri::Url;
use tauri::utils::acl::RemoteUrlPattern;

use crate::server::origin::origin_of;

/* a bare "/" pattern would match every path */
const SHELL_ENTRY: &str = "/{index.html}?";

/* the one rule: capability scope and command guards */
pub fn shell_entry_pattern(origin: &str) -> String {
    format!("{origin}{SHELL_ENTRY}")
}

/* native commands answer only the shell document */
pub fn is_shell_entry(origin: &str, url: &Url) -> bool {
    RemoteUrlPattern::from_str(&shell_entry_pattern(origin)).is_ok_and(|pattern| pattern.test(url))
}

/* agent pages never load as the main frame */
pub fn is_page_path(url: &Url) -> bool {
    let path = url.path().to_ascii_lowercase().replace("%2f", "/");
    let path = path.trim_start_matches('/');

    path == "page" || path.starts_with("page/")
}

/* the shell root plus only the pairing secret */
pub fn shell_pair_url(link: &str) -> Result<Url, String> {
    let parsed = Url::parse(link.trim()).map_err(|_| "the pairing link is not a URL".to_owned())?;
    let origin = origin_of(parsed.as_str())?;
    let kept: Vec<&str> = parsed
        .fragment()
        .unwrap_or_default()
        .split('&')
        .filter(|part| {
            part.split_once('=')
                .is_some_and(|(key, value)| matches!(key, "token" | "pair") && !value.is_empty())
        })
        .collect();
    let mut url = Url::parse(&format!("{origin}/"))
        .map_err(|error| format!("bad server URL {origin}: {error}"))?;

    if kept.is_empty() {
        return Err("the pairing link has no pairing code".to_owned());
    }

    url.set_fragment(Some(&kept.join("&")));
    Ok(url)
}

#[cfg(test)]
#[path = "shell-entry-tests.rs"]
mod tests;
