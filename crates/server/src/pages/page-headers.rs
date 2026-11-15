use axum::http::{HeaderMap, HeaderName, HeaderValue, header};

/* opaque origin; no same-origin, top navigation or popups */
pub const PLAY_POLICY: &str = "sandbox allow-scripts allow-forms allow-pointer-lock allow-modals; \
default-src 'none'; \
script-src 'unsafe-inline' https://cdnjs.cloudflare.com https://cdn.jsdelivr.net https://unpkg.com https://cdn.tailwindcss.com https://code.jquery.com; \
style-src 'unsafe-inline' https://cdnjs.cloudflare.com https://cdn.jsdelivr.net https://unpkg.com https://cdn.tailwindcss.com https://code.jquery.com https://fonts.googleapis.com; \
font-src https://cdnjs.cloudflare.com https://cdn.jsdelivr.net https://unpkg.com https://cdn.tailwindcss.com https://code.jquery.com https://fonts.gstatic.com; \
img-src data: blob: https://cdnjs.cloudflare.com https://cdn.jsdelivr.net https://unpkg.com https://cdn.tailwindcss.com https://code.jquery.com; \
connect-src 'none'; form-action 'none'; base-uri 'none'; webrtc 'block'";

/* the card preview: no scripts at all */
pub const STILL_POLICY: &str = "sandbox; \
default-src 'none'; \
script-src 'none'; \
style-src 'unsafe-inline' https://cdnjs.cloudflare.com https://cdn.jsdelivr.net https://unpkg.com https://cdn.tailwindcss.com https://code.jquery.com https://fonts.googleapis.com; \
font-src https://cdnjs.cloudflare.com https://cdn.jsdelivr.net https://unpkg.com https://cdn.tailwindcss.com https://code.jquery.com https://fonts.gstatic.com; \
img-src data: blob: https://cdnjs.cloudflare.com https://cdn.jsdelivr.net https://unpkg.com https://cdn.tailwindcss.com https://code.jquery.com; \
connect-src 'none'; form-action 'none'; base-uri 'none'; webrtc 'block'";

/* Chromium: no WebRTC, no other hosts */
pub const CONTENT_ALLOWLIST: &str = "(\"https://cdnjs.cloudflare.com/*\" \
\"https://cdn.jsdelivr.net/*\" \"https://unpkg.com/*\" \"https://cdn.tailwindcss.com/*\" \
\"https://code.jquery.com/*\" \"https://fonts.googleapis.com/*\" \"https://fonts.gstatic.com/*\"); \
redirects=allow";

/* the wrapper loads only its own frame */
pub const WRAPPER_ALLOWLIST: &str = "(response-origin)";

pub const PERMISSIONS_POLICY: &str = "accelerometer=(), autoplay=(), \
bluetooth=(), camera=(), clipboard-read=(), clipboard-write=(), display-capture=(), \
encrypted-media=(), fullscreen=(), gamepad=(), geolocation=(), gyroscope=(), hid=(), \
idle-detection=(), local-fonts=(), magnetometer=(), microphone=(), midi=(), payment=(), \
picture-in-picture=(), publickey-credentials-create=(), publickey-credentials-get=(), \
screen-wake-lock=(), serial=(), storage-access=(), usb=(), web-share=(), xr-spatial-tracking=()";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageMode {
    Play,
    Still,
}

/* the content document's policy */
pub fn content_policy(mode: PageMode) -> &'static str {
    match mode {
        PageMode::Play => PLAY_POLICY,
        PageMode::Still => STILL_POLICY,
    }
}

/* an origin can never add a directive */
fn plain_origin(origin: &str) -> bool {
    origin
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || b":/.-[]".contains(&byte))
}

/* self plus the validated CORS origins */
pub fn frame_ancestors(origins: &[HeaderValue]) -> String {
    let listed = origins
        .iter()
        .filter_map(|origin| origin.to_str().ok())
        .filter(|origin| plain_origin(origin));

    std::iter::once("frame-ancestors 'self'")
        .chain(listed)
        .collect::<Vec<_>>()
        .join(" ")
}

fn insert(headers: &mut HeaderMap, name: HeaderName, value: &'static str) {
    headers.insert(name, HeaderValue::from_static(value));
}

/* every page response, refusals included */
pub fn guard_headers(headers: &mut HeaderMap) {
    insert(headers, header::X_CONTENT_TYPE_OPTIONS, "nosniff");
    insert(headers, header::CACHE_CONTROL, "no-store");
    insert(headers, header::REFERRER_POLICY, "no-referrer");
    insert(
        headers,
        HeaderName::from_static("x-dns-prefetch-control"),
        "off",
    );
}

pub fn page_headers(headers: &mut HeaderMap, policy: HeaderValue, allowlist: &'static str) {
    guard_headers(headers);
    headers.insert(header::CONTENT_SECURITY_POLICY, policy);
    insert(headers, header::CONTENT_TYPE, "text/html; charset=utf-8");
    insert(
        headers,
        HeaderName::from_static("connection-allowlist"),
        allowlist,
    );
    insert(
        headers,
        HeaderName::from_static("cross-origin-opener-policy"),
        "same-origin",
    );
    insert(
        headers,
        HeaderName::from_static("cross-origin-resource-policy"),
        "same-site",
    );
    insert(
        headers,
        HeaderName::from_static("permissions-policy"),
        PERMISSIONS_POLICY,
    );
}

#[cfg(test)]
#[path = "page-headers-tests.rs"]
mod tests;
