#[path = "files-client.rs"]
pub mod files_client;
#[path = "files-demo.rs"]
pub mod files_demo;
#[path = "files-link.rs"]
pub mod files_link;
#[path = "files-path.rs"]
pub mod files_path;
#[path = "files-session.rs"]
pub mod files_session;
#[path = "files-view.rs"]
pub mod files_view;
#[path = "files-wire.rs"]
pub mod files_wire;

#[cfg(test)]
#[path = "files-view-tests.rs"]
mod view_tests;
