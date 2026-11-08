use super::*;
use crate::acp_sign_in_link::LINK_MARKER;

const URL: &str = "https://accounts.google.com/o/oauth2/v2/auth?response_type=code\
&redirect_uri=http%3A%2F%2F127.0.0.1%3A51234%2F&state=abc";

async fn links(text: &[u8]) -> Vec<SignInLink> {
    let mut found = Vec::new();

    read_links(text, |link| found.push(link)).await;

    found
}

#[tokio::test]
async fn a_helper_line_among_log_lines_gives_its_link() {
    let text = format!("warming up\n{LINK_MARKER}{URL}\nmore logs\n");
    let found = links(text.as_bytes()).await;

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].state, "abc");
}

#[tokio::test]
async fn a_huge_line_is_skipped_and_the_next_line_still_counts() {
    let mut text = vec![b'x'; 70_000];

    text.extend_from_slice(format!("\n{LINK_MARKER}{URL}").as_bytes());

    assert_eq!(links(&text).await.len(), 1);
}

#[tokio::test]
async fn a_marker_with_a_foreign_url_gives_nothing() {
    let text = format!("{LINK_MARKER}https://evil.example/o/oauth2/v2/auth?state=a\n");

    assert!(links(text.as_bytes()).await.is_empty());
}
