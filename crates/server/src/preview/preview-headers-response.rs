use axum::http::{HeaderMap, HeaderName, HeaderValue};

use crate::preview::cookie::is_markhor_set_cookie;
use crate::preview::headers::{is_hop, nominated, value};
use crate::preview::permissions_policy::with_no_capture;

const LOOPBACK_HOSTS: &[&str] = &["localhost", "127.0.0.1", "[::1]"];

pub struct Returning<'a> {
    pub upstream_port: u16,
    pub public_origin: &'a str,
    pub frame_policy: &'a HeaderValue,
    pub upgrade: bool,
}

pub fn rewrite_location(location: &str, upstream_port: u16, public_origin: &str) -> Option<String> {
    LOOPBACK_HOSTS.iter().find_map(|host| {
        let prefix = format!("http://{host}:{upstream_port}");
        let rest = location.strip_prefix(&prefix)?;
        let at_boundary = rest.is_empty() || rest.starts_with(['/', '?', '#']);

        at_boundary.then(|| format!("{public_origin}{rest}"))
    })
}

/* only markhor's ui may frame the page */
fn without_frame_ancestors(policy: &str) -> Option<String> {
    let kept: Vec<&str> = policy
        .split(',')
        .flat_map(|each| each.split(';'))
        .map(str::trim)
        .filter(|directive| !directive.is_empty())
        .filter(|directive| {
            let name = directive.split_whitespace().next().unwrap_or_default();

            !name.eq_ignore_ascii_case("frame-ancestors")
        })
        .collect();

    (!kept.is_empty()).then(|| kept.join("; "))
}

pub fn response_headers(upstream: &HeaderMap, ctx: &Returning) -> HeaderMap {
    let extra = nominated(upstream);
    let mut out = HeaderMap::new();

    for (name, original) in upstream {
        let key = name.as_str();

        if ctx.upgrade && matches!(key, "connection" | "upgrade") {
            out.append(name.clone(), original.clone());
            continue;
        }

        if is_hop(key, &extra) || matches!(key, "x-frame-options" | "permissions-policy") {
            continue;
        }

        if key == "set-cookie" && is_markhor_cookie(original) {
            continue;
        }

        if key == "content-security-policy" {
            if let Some(policy) = relaxed(original) {
                out.append(name.clone(), policy);
            }

            continue;
        }

        if key == "location" {
            out.append(name.clone(), moved(original, ctx));
            continue;
        }

        out.append(name.clone(), original.clone());
    }

    if !ctx.upgrade {
        out.append(
            HeaderName::from_static("content-security-policy"),
            ctx.frame_policy.clone(),
        );
        append_permissions_policy(&mut out, upstream);
    }

    out
}

fn append_permissions_policy(out: &mut HeaderMap, upstream: &HeaderMap) {
    let theirs: Vec<&str> = upstream
        .get_all("permissions-policy")
        .iter()
        .filter_map(|value| value.to_str().ok())
        .collect();

    if let Ok(merged) = HeaderValue::from_str(&with_no_capture(&theirs)) {
        out.append(HeaderName::from_static("permissions-policy"), merged);
    }
}

fn is_markhor_cookie(original: &HeaderValue) -> bool {
    original.to_str().is_ok_and(is_markhor_set_cookie)
}

fn relaxed(original: &HeaderValue) -> Option<HeaderValue> {
    let Ok(text) = original.to_str() else {
        return Some(original.clone());
    };
    let kept = without_frame_ancestors(text)?;

    Some(HeaderValue::from_str(&kept).unwrap_or_else(|_| original.clone()))
}

fn moved(original: &HeaderValue, ctx: &Returning) -> HeaderValue {
    original
        .to_str()
        .ok()
        .and_then(|text| rewrite_location(text, ctx.upstream_port, ctx.public_origin))
        .and_then(|text| HeaderValue::from_str(&text).ok())
        .unwrap_or_else(|| original.clone())
}

pub fn frame_policy(ui_origin: Option<&str>) -> Result<HeaderValue, String> {
    let ancestors = ui_origin.unwrap_or("'none'");

    value(&format!("frame-ancestors {ancestors}"))
}

#[cfg(test)]
#[path = "preview-headers-response-tests.rs"]
mod tests;
