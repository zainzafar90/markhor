use super::client::HttpReply;
use super::pages::DEV;

const FORBIDDEN: [&str; 4] = [
    "allow-same-origin",
    "allow-top-navigation",
    "allow-popups",
    "'unsafe-eval'",
];

pub fn policy(reply: &HttpReply) -> &str {
    reply.header("content-security-policy").unwrap()
}

pub fn assert_guarded(reply: &HttpReply) {
    assert_eq!(
        reply.header("content-type"),
        Some("text/html; charset=utf-8")
    );
    assert_eq!(reply.header("x-content-type-options"), Some("nosniff"));
    assert_eq!(reply.header("cache-control"), Some("no-store"));
    assert_eq!(reply.header("referrer-policy"), Some("no-referrer"));
    assert_eq!(
        reply.header("cross-origin-opener-policy"),
        Some("same-origin")
    );
    assert_eq!(
        reply.header("cross-origin-resource-policy"),
        Some("same-site")
    );
    assert!(
        reply
            .header("permissions-policy")
            .unwrap()
            .contains("camera=()")
    );
    assert_eq!(reply.header("access-control-allow-origin"), None);
    assert_eq!(reply.header("set-cookie"), None);
    assert_eq!(reply.header("x-frame-options"), None);

    assert_eq!(reply.header("x-dns-prefetch-control"), Some("off"));

    for token in FORBIDDEN {
        assert!(!policy(reply).contains(token), "{token}");
    }
}

/* the trusted frame: framing limits, one child */
pub fn assert_wrapper(reply: &HttpReply) {
    assert_guarded(reply);
    assert!(policy(reply).ends_with(&format!("; frame-ancestors 'self' {DEV}")));
    assert!(policy(reply).contains("; default-src 'none'; frame-src http://127.0.0.1:"));
    assert!(policy(reply).contains("/content; style-src 'sha256-"));
    assert_eq!(reply.header("connection-allowlist"), None);
    assert!(!reply.body.contains("<script"));
}

/* an opaque parent fails every frame-ancestors */
pub fn assert_content(reply: &HttpReply) {
    assert_guarded(reply);
    assert!(!policy(reply).contains("frame-ancestors"));
    assert!(policy(reply).ends_with("; base-uri 'none'; webrtc 'block'"));
    assert!(
        reply
            .header("connection-allowlist")
            .unwrap()
            .ends_with("); redirects=allow")
    );
}
