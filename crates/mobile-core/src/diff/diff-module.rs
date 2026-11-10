#[path = "diff-branch-name.rs"]
pub mod diff_branch_name;
#[path = "diff-client.rs"]
pub mod diff_client;
#[path = "diff-demo.rs"]
pub mod diff_demo;
#[path = "diff-git-actions.rs"]
pub mod diff_git_actions;
#[path = "diff-git-branches.rs"]
pub mod diff_git_branches;
#[path = "diff-git-outcome.rs"]
pub mod diff_git_outcome;
#[path = "diff-lines.rs"]
pub mod diff_lines;
#[path = "diff-session.rs"]
pub mod diff_session;
#[path = "diff-view.rs"]
pub mod diff_view;
#[path = "diff-wire.rs"]
pub mod diff_wire;

#[cfg(test)]
#[path = "diff-view-tests.rs"]
mod view_tests;
