use axum::http::HeaderValue;
use base64ct::{Base64, Encoding};
use sha2::{Digest, Sha256};

use crate::pages::headers::{PageMode, frame_ancestors};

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

/* frame-src stops the child leaving the origin */
pub fn wrapper_policy_text(mode: PageMode, origins: &[HeaderValue]) -> String {
    let sandbox = format!("sandbox {}", sandbox_tokens(mode));

    format!(
        "{}; default-src 'none'; frame-src 'self'; style-src {}; base-uri 'none'; \
form-action 'none'; webrtc 'block'; {}",
        sandbox.trim_end(),
        style_hash(),
        frame_ancestors(origins)
    )
}

pub fn wrapper_policy(mode: PageMode, origins: &[HeaderValue]) -> HeaderValue {
    HeaderValue::from_str(&wrapper_policy_text(mode, origins)).unwrap_or_else(|error| {
        tracing::error!(%error, "cannot build the page wrapper policy; nothing may frame it");

        HeaderValue::from_static("sandbox; default-src 'none'; frame-ancestors 'none'")
    })
}

/* id and ticket are hex; no agent bytes here */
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
        let play = wrapper_policy_text(PageMode::Play, &[]);
        let still = wrapper_policy_text(PageMode::Still, &[]);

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
}
