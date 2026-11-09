use markhor_contract::chat_group::CreateChatGroup;
use markhor_contract::project_merge_method::{ProjectMergeMethod, SetProjectMergeMethod};
use markhor_contract::worktree::{RemoveWorktreeReply, WorktreeList};
use markhor_contract::worktree_base::BaseList;
use markhor_contract::worktree_cleanup::{CleanupReport, CleanupRequest};
use markhor_contract::worktree_edit::{
    BranchRenamedReply, ForceRemove, ForceRemoveReply, MovedFolderReply, RenameBranch,
};
use markhor_contract::worktree_reuse::ReusableList;
use markhor_contract::worktree_settings::{
    ProjectEnvCopy, ProjectNewChats, SetProjectEnvCopy, SetProjectNewChats, SetWorktreeSettings,
    WorktreeSettings,
};
use markhor_contract::worktree_setup::WorktreeSetup;
use markhor_contract::write::{ConversationCreatedReply, CreateConversation};

use super::{FixtureCheck, assert_round_trip};

pub const WORKTREE_TYPED: &[FixtureCheck] = &[
    (
        "conversation-create-worktree-named",
        assert_round_trip::<CreateConversation>,
    ),
    (
        "conversation-create-worktree-base",
        assert_round_trip::<CreateConversation>,
    ),
    (
        "conversation-created-reply-base-fetch",
        assert_round_trip::<ConversationCreatedReply>,
    ),
    (
        "chat-group-create-base",
        assert_round_trip::<CreateChatGroup>,
    ),
    (
        "reply-worktree-kept-guards",
        assert_round_trip::<RemoveWorktreeReply>,
    ),
    ("worktree-list-sized", assert_round_trip::<WorktreeList>),
    (
        "project-merge-method",
        assert_round_trip::<ProjectMergeMethod>,
    ),
    (
        "project-merge-method-set",
        assert_round_trip::<SetProjectMergeMethod>,
    ),
    ("worktree-bases", assert_round_trip::<BaseList>),
    ("worktree-reusable", assert_round_trip::<ReusableList>),
    ("worktree-settings", assert_round_trip::<WorktreeSettings>),
    (
        "worktree-settings-set",
        assert_round_trip::<SetWorktreeSettings>,
    ),
    ("worktree-env-copy", assert_round_trip::<ProjectEnvCopy>),
    ("worktree-new-chats", assert_round_trip::<ProjectNewChats>),
    (
        "worktree-new-chats-set",
        assert_round_trip::<SetProjectNewChats>,
    ),
    (
        "worktree-env-copy-set",
        assert_round_trip::<SetProjectEnvCopy>,
    ),
    (
        "worktree-cleanup-request",
        assert_round_trip::<CleanupRequest>,
    ),
    (
        "worktree-cleanup-report",
        assert_round_trip::<CleanupReport>,
    ),
    ("worktree-rename-request", assert_round_trip::<RenameBranch>),
    (
        "reply-worktree-renamed",
        assert_round_trip::<BranchRenamedReply>,
    ),
    ("worktree-force-request", assert_round_trip::<ForceRemove>),
    (
        "reply-worktree-force-removed",
        assert_round_trip::<ForceRemoveReply>,
    ),
    (
        "reply-worktree-moved",
        assert_round_trip::<MovedFolderReply>,
    ),
    ("worktree-setup", assert_round_trip::<WorktreeSetup>),
];
