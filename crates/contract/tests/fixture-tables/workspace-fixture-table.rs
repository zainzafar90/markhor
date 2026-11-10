use markhor_contract::browse::BrowsePage;
use markhor_contract::git::{DiffReply, PublishBody, PublishReply};
use markhor_contract::git_action::{
    GitActionReply, GitBranchBody, GitCommitBody, GitMergeBaseBody, GitMergeBody, GitMergeOptions,
    GitPrBody, GitPushBody, GitSyncBody,
};
use markhor_contract::git_status::{GitBranchList, GitStatusReply};
use markhor_contract::project::{
    CloneProject, CreateProject, OpenProject, ProjectList, ProjectReply, UpdateProject,
};
use markhor_contract::project_script::{
    ProjectScripts, ScriptRunList, ScriptRunReply, SetProjectScripts, StartScriptRun,
};
use markhor_contract::reply::ErrorReply;
use markhor_contract::turn_diff::{TurnDiffReply, TurnList, TurnPatchReply};
use markhor_contract::worktree::{RemoveWorktreeReply, WorktreeList};
use markhor_contract::write::{ArchiveConversation, ArchiveReply, CreateConversation};

use super::{FixtureCheck, assert_round_trip};
use markhor_contract::checkpoint::{RestoreDone, RestoreRequest};

pub const WORKSPACE_TYPED: &[FixtureCheck] = &[
    (
        "conversation-create-in-project",
        assert_round_trip::<CreateConversation>,
    ),
    (
        "conversation-archive",
        assert_round_trip::<ArchiveConversation>,
    ),
    ("reply-archive", assert_round_trip::<ArchiveReply>),
    ("reply-unarchive", assert_round_trip::<ArchiveReply>),
    ("project-create", assert_round_trip::<CreateProject>),
    ("project-open", assert_round_trip::<OpenProject>),
    ("project-clone", assert_round_trip::<CloneProject>),
    ("project-update", assert_round_trip::<UpdateProject>),
    (
        "project-update-defaults",
        assert_round_trip::<UpdateProject>,
    ),
    ("reply-project", assert_round_trip::<ProjectReply>),
    ("reply-project-defaults", assert_round_trip::<ProjectReply>),
    ("project-list", assert_round_trip::<ProjectList>),
    ("browse-page", assert_round_trip::<BrowsePage>),
    ("worktree-list", assert_round_trip::<WorktreeList>),
    (
        "reply-worktree-removed",
        assert_round_trip::<RemoveWorktreeReply>,
    ),
    (
        "reply-worktree-kept",
        assert_round_trip::<RemoveWorktreeReply>,
    ),
    ("reply-diff", assert_round_trip::<DiffReply>),
    ("publish-request", assert_round_trip::<PublishBody>),
    ("reply-publish", assert_round_trip::<PublishReply>),
    (
        "reply-error-path-outside-home",
        assert_round_trip::<ErrorReply>,
    ),
    ("reply-error-gh-logged-out", assert_round_trip::<ErrorReply>),
    (
        "reply-error-checkpoint-unavailable",
        assert_round_trip::<ErrorReply>,
    ),
    (
        "project-scripts-set",
        assert_round_trip::<SetProjectScripts>,
    ),
    ("reply-project-scripts", assert_round_trip::<ProjectScripts>),
    ("script-run-start", assert_round_trip::<StartScriptRun>),
    ("reply-script-run", assert_round_trip::<ScriptRunReply>),
    ("script-run-list", assert_round_trip::<ScriptRunList>),
    (
        "checkpoint-restore-request",
        assert_round_trip::<RestoreRequest>,
    ),
    (
        "reply-checkpoint-restore-done",
        assert_round_trip::<RestoreDone>,
    ),
    ("reply-turn-list", assert_round_trip::<TurnList>),
    ("reply-turn-diff", assert_round_trip::<TurnDiffReply>),
    ("reply-turn-diff-now", assert_round_trip::<TurnDiffReply>),
    ("reply-turn-diff-range", assert_round_trip::<TurnDiffReply>),
    (
        "reply-turn-diff-raw-name",
        assert_round_trip::<TurnDiffReply>,
    ),
    ("reply-turn-patch", assert_round_trip::<TurnPatchReply>),
    (
        "reply-turn-patch-too-large",
        assert_round_trip::<TurnPatchReply>,
    ),
    ("reply-git-status", assert_round_trip::<GitStatusReply>),
    (
        "reply-git-status-detached",
        assert_round_trip::<GitStatusReply>,
    ),
    (
        "reply-git-status-submodule",
        assert_round_trip::<GitStatusReply>,
    ),
    ("git-commit-request", assert_round_trip::<GitCommitBody>),
    ("git-push-request", assert_round_trip::<GitPushBody>),
    ("git-sync-request", assert_round_trip::<GitSyncBody>),
    ("git-pr-request", assert_round_trip::<GitPrBody>),
    ("git-merge-request", assert_round_trip::<GitMergeBody>),
    (
        "git-merge-request-checks",
        assert_round_trip::<GitMergeBody>,
    ),
    (
        "git-merge-request-squash",
        assert_round_trip::<GitMergeBody>,
    ),
    ("git-branch-request", assert_round_trip::<GitBranchBody>),
    (
        "git-merge-base-request",
        assert_round_trip::<GitMergeBaseBody>,
    ),
    (
        "reply-git-merge-options",
        assert_round_trip::<GitMergeOptions>,
    ),
    (
        "publish-request-confirmed",
        assert_round_trip::<PublishBody>,
    ),
    ("reply-git-action", assert_round_trip::<GitActionReply>),
    (
        "reply-git-action-queued",
        assert_round_trip::<GitActionReply>,
    ),
    ("reply-git-branches", assert_round_trip::<GitBranchList>),
];
