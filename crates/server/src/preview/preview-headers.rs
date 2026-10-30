use axum::http::{HeaderMap, HeaderValue, header};

use crate::preview::cookie::without_markhor_cookies;

const HOP: &[&str] = &[
    "connection",
    "keep-alive",
    "proxy-connection",
    "proxy-authenticate",
    "proxy-authorization",
    "te",
    "trailer",
    "transfer-encoding",
    "upgrade",
];

pub struct Outgoing<'a> {
    pub public_host: &'a str,
    pub upstream_port: u16,
    pub websocket: bool,
}

pub fn public_host(headers: &HeaderMap) -> Option<String> {
    let host = headers.get(header::HOST)?.to_str().ok()?;
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':' | '[' | ']');

    (!host.is_empty() && host.len() <= 255 && host.chars().all(plain)).then(|| host.to_owned())
}

pub fn is_websocket(headers: &HeaderMap) -> bool {
    let upgrade = headers
        .get(header::UPGRADE)
        .is_some_and(|value| value.as_bytes().eq_ignore_ascii_case(b"websocket"));

    upgrade && nominated(headers).iter().any(|name| name == "upgrade")
}

/* the gateway swaps in a local Origin, so the page's own is checked first */
pub fn websocket_origin_ok(headers: &HeaderMap, public_host: &str) -> bool {
    let own = format!("http://{public_host}");

    headers.get_all(header::ORIGIN).iter().all(|origin| {
        origin
            .to_str()
            .is_ok_and(|origin| origin.eq_ignore_ascii_case(&own))
    })
}

pub(super) fn nominated(headers: &HeaderMap) -> Vec<String> {
    headers
        .get_all(header::CONNECTION)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .map(|name| name.trim().to_ascii_lowercase())
        .collect()
}

pub(super) fn is_hop(name: &str, extra: &[String]) -> bool {
    HOP.contains(&name) || extra.iter().any(|each| each == name)
}

fn is_proxy_identity(name: &str) -> bool {
    name == "forwarded" || name == "x-real-ip" || name.starts_with("x-forwarded-")
}

pub(super) fn value(text: &str) -> Result<HeaderValue, String> {
    HeaderValue::from_str(text).map_err(|error| format!("bad header value: {error}"))
}

pub fn request_headers(incoming: &HeaderMap, ctx: &Outgoing) -> Result<HeaderMap, String> {
    let extra = nominated(incoming);
    let mut out = HeaderMap::new();

    for (name, original) in incoming {
        let key = name.as_str();

        if is_hop(key, &extra) || is_proxy_identity(key) || matches!(key, "host" | "cookie") {
            continue;
        }

        if key == "origin" && ctx.websocket {
            continue;
        }

        out.append(name.clone(), original.clone());
    }

    let cookies: Vec<&str> = incoming
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|each| each.to_str().ok())
        .collect();

    if let Some(kept) = without_markhor_cookies(&cookies) {
        out.insert(header::COOKIE, value(&kept)?);
    }

    out.insert(
        header::HOST,
        value(&format!("localhost:{}", ctx.upstream_port))?,
    );
    out.insert("x-forwarded-host", value(ctx.public_host)?);
    out.insert("x-forwarded-proto", HeaderValue::from_static("http"));

    if ctx.websocket {
        let origin = format!("http://localhost:{}", ctx.upstream_port);

        out.insert(header::ORIGIN, value(&origin)?);
        out.insert(header::CONNECTION, HeaderValue::from_static("upgrade"));
        out.insert(header::UPGRADE, HeaderValue::from_static("websocket"));
    }

    Ok(out)
}

#[cfg(test)]
#[path = "preview-headers-request-tests.rs"]
mod tests;
