import { readConversationCreatedReply } from "../conversation/conversation-created-contract.ts";
import { readCreateConversation } from "../conversation/conversation-contract.ts";
import { readCreateChatGroup } from "../conversation/chat-group-request-contract.ts";
import { readBaseList } from "./worktree-base-contract.ts";
import {
  readBranchRenamedReply,
  readForceRemove,
  readForceRemoveReply,
  readMovedFolderReply,
  readRenameBranch,
  readReusableList,
  readWorktreeSetup,
} from "./worktree-edit-contract.ts";
import {
  readProjectEnvCopy,
  readProjectNewChats,
  readSetProjectEnvCopy,
  readSetProjectNewChats,
  readSetWorktreeSettings,
  readWorktreeSettings,
} from "./worktree-settings-contract.ts";
import { readCleanupReport, readCleanupRequest } from "./worktree-cleanup-contract.ts";
import { readRemoveWorktreeReply, readWorktreeList } from "./worktree-contract.ts";

export const WORKTREE_READERS: Record<string, (value: unknown) => unknown> = {
  "conversation-create-worktree-named.json": readCreateConversation,
  "conversation-create-worktree-base.json": readCreateConversation,
  "conversation-created-reply-base-fetch.json": readConversationCreatedReply,
  "chat-group-create-base.json": readCreateChatGroup,
  "reply-worktree-kept-guards.json": readRemoveWorktreeReply,
  "worktree-list-sized.json": readWorktreeList,
  "worktree-bases.json": readBaseList,
  "worktree-reusable.json": readReusableList,
  "worktree-settings.json": readWorktreeSettings,
  "worktree-settings-set.json": readSetWorktreeSettings,
  "worktree-env-copy.json": readProjectEnvCopy,
  "worktree-env-copy-set.json": readSetProjectEnvCopy,
  "worktree-new-chats.json": readProjectNewChats,
  "worktree-new-chats-set.json": readSetProjectNewChats,
  "worktree-cleanup-request.json": readCleanupRequest,
  "worktree-cleanup-report.json": readCleanupReport,
  "worktree-rename-request.json": readRenameBranch,
  "reply-worktree-renamed.json": readBranchRenamedReply,
  "worktree-force-request.json": readForceRemove,
  "reply-worktree-force-removed.json": readForceRemoveReply,
  "reply-worktree-moved.json": readMovedFolderReply,
  "worktree-setup.json": readWorktreeSetup,
};

export const WORKTREE_OPTIONAL: Record<string, readonly string[]> = {
  "conversation-create-worktree-named.json": [
    "harness",
    "project_id",
    "mode",
    "subagents",
    "base",
    "branch",
  ],
  "conversation-create-worktree-base.json": [
    "harness",
    "project_id",
    "mode",
    "subagents",
    "base",
    "reuse_worktree",
  ],
  "conversation-created-reply-base-fetch.json": ["base_fetch"],
  "chat-group-create-base.json": [
    "project_id",
    "model",
    "effort",
    "permission_mode",
    "attachments",
    "images_as_files",
    "base",
  ],
  "worktree-list-sized.json": ["size_approx", "last_file_change"],
  "worktree-settings-set.json": [
    "worktree_branch_prefix",
    "worktrees_root",
    "cleanup_after_merge",
    "idle_days",
  ],
  "worktree-cleanup-request.json": ["project_id", "ids"],
  "worktree-cleanup-report.json": ["skipped"],
};
