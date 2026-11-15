use serde_json::{Value, json};
use url::Url;

use crate::ffi::ffi_error::CoreError;
use crate::pages::pages_wire::safe_link_id;

/* same list as the server's page policy */
const LIBRARY_HOSTS: [&str; 7] = [
    "cdnjs.cloudflare.com",
    "cdn.jsdelivr.net",
    "unpkg.com",
    "cdn.tailwindcss.com",
    "code.jquery.com",
    "fonts.googleapis.com",
    "fonts.gstatic.com",
];

const LIBRARY_TYPES: [&str; 4] = ["script", "style-sheet", "font", "image"];

fn refused() -> CoreError {
    CoreError::invalid("the page link is not valid")
}

/* WebKit rule regex: escape every metacharacter */
fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);

    for character in text.chars() {
        if "\\.*+?^$()[]{}|".contains(character) {
            out.push('\\');
        }

        out.push(character);
    }

    out
}

/* /page/<id> with no query or fragment */
fn page_route(url: &Url) -> Option<(String, &str)> {
    let web = matches!(url.scheme(), "http" | "https") && url.host_str().is_some();
    let id = url.path().strip_prefix("/page/")?;
    let plain = url.query().is_none() && url.fragment().is_none() && url.username().is_empty();

    if !web || !plain || !safe_link_id(id) {
        return None;
    }

    Some((url.origin().ascii_serialization(), id))
}

fn block_everything() -> Value {
    json!({ "trigger": { "url-filter": ".*" }, "action": { "type": "block" } })
}

fn allow_document(filter: String) -> Value {
    json!({
        "trigger": {
            "url-filter": filter,
            "url-filter-is-case-sensitive": true,
            "resource-type": ["document"],
        },
        "action": { "type": "ignore-previous-rules" },
    })
}

fn allow_library(host: &str) -> Value {
    json!({
        "trigger": {
            "url-filter": format!("^https://{}/", escaped(host)),
            "resource-type": LIBRARY_TYPES,
        },
        "action": { "type": "ignore-previous-rules" },
    })
}

/* block all, then the page pair and libraries */
pub fn page_content_rules(page_url: &str) -> Result<String, CoreError> {
    let url = Url::parse(page_url).map_err(|_| refused())?;
    let (origin, id) = page_route(&url).ok_or_else(refused)?;
    let page = format!("^{}/page/{}", escaped(&origin), escaped(id));
    let mut rules = vec![
        block_everything(),
        allow_document(format!("{page}$")),
        allow_document(format!(r"{page}/content\?t=[0-9a-f]+$")),
    ];

    rules.extend(LIBRARY_HOSTS.iter().map(|host| allow_library(host)));

    Ok(Value::Array(rules).to_string())
}

/* WKContentRuleList JSON for one page link */
#[uniffi::export]
pub fn page_content_rule_list(page_url: String) -> Result<String, CoreError> {
    page_content_rules(&page_url)
}

#[cfg(test)]
#[path = "pages-content-rules-tests.rs"]
mod tests;
