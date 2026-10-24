//! Published fingerprint vector. The browser client recomputes the same
//! value with WebCrypto (apps/web/tests/intake-fingerprint.test.mjs), so
//! both sides must agree on the canonical form, including JSON escapes.

use zenro_intake::Submission;

/// Quotes, backslash, newline, tab, a C0 control, non-BMP and U+2028.
pub const VECTOR_TEXT: &str =
    "Quote \" backslash \\ newline\n tab\t ctrl\u{1} emoji \u{1F642} sep\u{2028} end";
pub const VECTOR_CONVERSATION: &str = "conv-browser";
pub const VECTOR_FINGERPRINT: &str =
    "bd07618ea601f6257afc6062ec929429e1a10d2a01a0e0b0ad2f39437e2d5778";

#[test]
fn fingerprint_matches_the_published_vector() {
    let sub = Submission::queue_next("any-id-is-ignored", VECTOR_TEXT);
    assert_eq!(sub.fingerprint(VECTOR_CONVERSATION), VECTOR_FINGERPRINT);
    let other = Submission::queue_next("another-id", VECTOR_TEXT);
    assert_eq!(
        other.fingerprint(VECTOR_CONVERSATION),
        sub.fingerprint(VECTOR_CONVERSATION),
        "the command ID is not part of the intent"
    );
}
