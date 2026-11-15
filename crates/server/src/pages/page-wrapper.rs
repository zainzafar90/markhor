use axum::http::HeaderValue;
use base64ct::{Base64, Encoding};
use sha2::{Digest, Sha256};

use crate::pages::headers::PageMode;

const STYLE: &str = "html,body,iframe{margin:0;border:0;width:100%;height:100%;display:block}";

/* never add same-origin, top navigation or popups */
const PLAY_SANDBOX: &str = "allow-scripts allow-forms allow-pointer-lock allow-modals";

fn sandbox_tokens(mode: PageMode) -> &'static str {
    match mode {
        PageMode::Play => PLAY_SANDBOX,
        PageMode::Still => "",
    }
}

fn style_hash() -> String {
    format!("'sha256-{}'", Base64::encode_string(&Sha256::digest(STYLE)))
}

/* a Host value can never add a source or directive */
fn plain_host(host: &str) -> bool {
    !host.is_empty()
        && host.len() <= 255
        && host
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b".-:[]".contains(&byte))
}

/* WebKit matches no 'self' in a sandboxed frame */
pub fn content_source(host: Option<&str>, id: &str) -> String {
    match host.filter(|host| plain_host(host)) {
        Some(host) => format!("http://{host}/page/{id}/content https://{host}/page/{id}/content"),
        None => "'self'".to_owned(),
    }
}

/* frame-src stops the child leaving its path */
pub fn wrapper_policy_text(mode: PageMode, ancestors: &str, frame_src: &str) -> String {
    let sandbox = format!("sandbox {}", sandbox_tokens(mode));

    format!(
        "{}; default-src 'none'; frame-src {frame_src}; style-src {}; base-uri 'none'; \
form-action 'none'; webrtc 'block'; {ancestors}",
        sandbox.trim_end(),
        style_hash(),
    )
}

pub fn wrapper_policy(mode: PageMode, ancestors: &str, frame_src: &str) -> HeaderValue {
    HeaderValue::from_str(&wrapper_policy_text(mode, ancestors, frame_src)).unwrap_or_else(
        |error| {
            tracing::error!(%error, "cannot build the page wrapper policy; nothing may frame it");

            HeaderValue::from_static("sandbox; default-src 'none'; frame-ancestors 'none'")
        },
    )
}

/* hex id and ticket; no agent bytes */
pub fn wrapper_html(id: &str, mode: PageMode, ticket: &str) -> String {
    let query = match mode {
        PageMode::Play => format!("?t={ticket}"),
        PageMode::Still => format!("?still=1&amp;t={ticket}"),
    };

    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><style>{STYLE}</style></head>\
<body><iframe src=\"/page/{id}/content{query}\" sandbox=\"{}\" referrerpolicy=\"no-referrer\" \
allow=\"\"></iframe></body></html>",
        sandbox_tokens(mode)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "0123456789abcdef0123456789abcdef";
    const TICKET: &str = "fedcba9876543210fedcba9876543210";

    #[test]
    fn the_wrapper_frames_only_its_content_with_the_mode_sandbox() {
        let play = wrapper_html(ID, PageMode::Play, TICKET);
        let still = wrapper_html(ID, PageMode::Still, TICKET);

        assert!(play.contains(&format!(
            "src=\"/page/{ID}/content?t={TICKET}\" sandbox=\"{PLAY_SANDBOX}\""
        )));
        assert!(still.contains(&format!(
            "src=\"/page/{ID}/content?still=1&amp;t={TICKET}\" sandbox=\"\""
        )));
        assert_eq!(play.matches("<iframe").count(), 1);
        assert!(!play.contains("<script") && !still.contains("<script"));
    }

    #[test]
    fn the_policy_hashes_the_one_style_and_runs_nothing() {
        let ancestors = "frame-ancestors 'self'";
        let play = wrapper_policy_text(PageMode::Play, ancestors, "'self'");
        let still = wrapper_policy_text(PageMode::Still, ancestors, "'self'");

        assert!(play.starts_with(&format!(
            "sandbox {PLAY_SANDBOX}; default-src 'none'; frame-src 'self'; style-src 'sha256-"
        )));
        assert!(still.starts_with("sandbox; default-src 'none'; frame-src 'self';"));
        assert!(play.ends_with("webrtc 'block'; frame-ancestors 'self'"));
        assert_eq!(
            style_hash(),
            "'sha256-Apyktckb/ejvW5DD4ynkj/+N2CGpcPZ9BpOdXuy4prk='"
        );

        for policy in [&play, &still] {
            assert!(!policy.contains("script-src") && !policy.contains("unsafe"));
            assert!(!policy.contains("allow-same-origin") && !policy.contains("allow-popups"));
            assert!(!policy.contains("allow-top-navigation"));
        }
    }

    #[test]
    fn the_child_may_load_only_its_own_content_path() {
        assert_eq!(
            content_source(Some("127.0.0.1:7420"), ID),
            format!(
                "http://127.0.0.1:7420/page/{ID}/content https://127.0.0.1:7420/page/{ID}/content"
            )
        );
        assert_eq!(
            content_source(Some("[::1]:7420"), ID),
            format!("http://[::1]:7420/page/{ID}/content https://[::1]:7420/page/{ID}/content")
        );

        for host in [
            None,
            Some(""),
            Some("evil.example; script-src *"),
            Some("a b"),
            Some("host/path"),
            Some("'self'"),
            Some("x,y"),
        ] {
            assert_eq!(content_source(host, ID), "'self'", "{host:?}");
        }

        assert_eq!(content_source(Some(&"a".repeat(256)), ID), "'self'");
    }
}
