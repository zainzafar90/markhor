#[path = "pages-client.rs"]
pub mod pages_client;
#[path = "pages-content-rules.rs"]
pub mod pages_content_rules;
#[path = "pages-demo.rs"]
pub mod pages_demo;
#[path = "pages-records.rs"]
pub mod pages_records;
#[path = "pages-rule.rs"]
pub mod pages_rule;
#[path = "pages-session.rs"]
pub mod pages_session;
#[path = "pages-url.rs"]
pub mod pages_url;
#[path = "pages-wire.rs"]
pub mod pages_wire;

#[cfg(test)]
#[path = "pages-session-tests.rs"]
mod session_tests;
