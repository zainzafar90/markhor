import { ACCOUNT_OPTIONAL, ACCOUNT_READERS } from "./account-fixture-kit.ts";
import { ACP_OPTIONAL, ACP_READERS } from "./acp-fixture-kit.ts";
import { AGENT_TOOLS_READERS } from "./agent-tools-fixture-kit.ts";
import { AGENT_CLI_READERS } from "./agent-cli-fixture-kit.ts";
import { ATTACHMENT_OPTIONAL, ATTACHMENT_READERS } from "./attachment-fixture-kit.ts";
import { readBlock } from "./block-contract.ts";
import { CHAT_GROUP_OPTIONAL, CHAT_GROUP_READERS } from "./chat-group-fixture-kit.ts";
import { BOOKMARK_OPTIONAL, BOOKMARK_READERS } from "./bookmark-fixture-kit.ts";
import { CHECKPOINT_READERS } from "./checkpoint-fixture-kit.ts";
import { readBrowsePage } from "./browse-contract.ts";
import { readChatFindResults } from "./chat-find-contract.ts";
import { readChatSettings, readChatSettingsReply } from "./chat-settings-contract.ts";
import { COMPOSER_READERS } from "./composer-fixture-kit.ts";
import { readArchiveConversation, readArchiveReply } from "./conversation-archive-contract.ts";
import { readCreateConversation } from "./conversation-contract.ts";
import { FILE_OPTIONAL, FILE_READERS } from "./file-fixture-kit.ts";
import { HANDOFF_OPTIONAL, HANDOFF_READERS } from "./handoff-fixture-kit.ts";
import { IMPORT_READERS } from "./import-fixture-kit.ts";
import { readMarkChange, readMarksReply } from "./conversation-marks-contract.ts";
import {
  readGitActionReply,
  readGitBranchBody,
  readGitCommitBody,
  readGitMergeBody,
  readGitMergeOptions,
  readGitPrBody,
  readGitPushBody,
} from "./git-action-contract.ts";
import { readDiffReply, readPublishBody, readPublishReply } from "./git-contract.ts";
import { readGitBranchList, readGitStatusReply } from "./git-status-contract.ts";
import { readPairClaim, readPairedDevice, readPeerList } from "./hub-contract.ts";
import { readModelsReply } from "./model-list-contract.ts";
import { PROJECT_SEARCH_READERS } from "./project-search-fixture-kit.ts";
import { PULL_REQUEST_READERS } from "./pull-request-fixture-kit.ts";
import { readEditCommand, readMoveCommand, readSteerQueued } from "./queue-edit-contract.ts";
import {
  readCloneProject,
  readCreateProject,
  readOpenProject,
  readProjectList,
  readProjectReply,
  readUpdateProject,
} from "./project-contract.ts";
import { REWIND_OPTIONAL, REWIND_READERS } from "./rewind-fixture-kit.ts";
import { SHARE_OPTIONAL, SHARE_READERS } from "./share-fixture-kit.ts";
import { PREVIEW_READERS } from "./preview-fixture-kit.ts";
import { DEVICE_OPTIONAL, DEVICE_READERS } from "./device-fixture-kit.ts";
import { TERMINAL_READERS } from "./terminal-fixture-kit.ts";
import { readTimelineTurns, readTurnPreview } from "./timeline-contract.ts";
import { SCHEDULE_READERS } from "./schedule-fixture-kit.ts";
import { TOOL_READERS } from "./tool-fixture-kit.ts";
import { TRANSFER_OPTIONAL, TRANSFER_READERS } from "./transfer-fixture-kit.ts";
import { readLimitsReply } from "./usage-limits-contract.ts";
import { readChatUsageReply, readUsageSummaryReply } from "./usage-summary-contract.ts";
import { readRemoveWorktreeReply, readWorktreeList } from "./worktree-contract.ts";
import { WORKTREE_OPTIONAL, WORKTREE_READERS } from "./worktree-fixture-kit.ts";

const WORKSPACE_READERS: Record<string, (value: unknown) => unknown> = {
  "browse-page.json": readBrowsePage,
  "chat-settings.json": readChatSettings,
  "command-edit.json": readEditCommand,
  "command-move.json": readMoveCommand,
  "command-steer-queued.json": readSteerQueued,
  "reply-chat-settings.json": readChatSettingsReply,
  "conversation-archive.json": readArchiveConversation,
  "conversation-create-in-project.json": readCreateConversation,
  "project-clone.json": readCloneProject,
  "project-create.json": readCreateProject,
  "project-list.json": readProjectList,
  "project-open.json": readOpenProject,
  "project-update.json": readUpdateProject,
  "publish-request.json": readPublishBody,
  "publish-request-confirmed.json": readPublishBody,
  "git-commit-request.json": readGitCommitBody,
  "git-push-request.json": readGitPushBody,
  "git-pr-request.json": readGitPrBody,
  "git-merge-request.json": readGitMergeBody,
  "git-merge-request-squash.json": readGitMergeBody,
  "reply-git-merge-options.json": readGitMergeOptions,
  "git-branch-request.json": readGitBranchBody,
  "reply-git-action.json": readGitActionReply,
  "reply-git-action-queued.json": readGitActionReply,
  "reply-git-branches.json": readGitBranchList,
  "reply-git-status.json": readGitStatusReply,
  "reply-git-status-detached.json": readGitStatusReply,
  "reply-archive.json": readArchiveReply,
  "reply-diff.json": readDiffReply,
  "reply-project.json": readProjectReply,
  "reply-publish.json": readPublishReply,
  "reply-unarchive.json": readArchiveReply,
  "reply-worktree-kept.json": readRemoveWorktreeReply,
  "reply-worktree-removed.json": readRemoveWorktreeReply,
  "worktree-list.json": readWorktreeList,
};

const USAGE_READERS: Record<string, (value: unknown) => unknown> = {
  ...TOOL_READERS,
  "block-compaction.json": (value) => readBlock(value, "block"),
  "conversation-mark-seen.json": readMarkChange,
  "conversation-mark-snooze.json": readMarkChange,
  "reply-marks.json": readMarksReply,
  "reply-chat-usage.json": readChatUsageReply,
  "reply-models.json": readModelsReply,
  "reply-usage-limits.json": readLimitsReply,
  "reply-usage-summary.json": readUsageSummaryReply,
};

const HUB_READERS: Record<string, (value: unknown) => unknown> = {
  "peer-list.json": readPeerList,
  "pair-claim.json": readPairClaim,
  "reply-paired-device.json": readPairedDevice,
};

const FIND_READERS: Record<string, (value: unknown) => unknown> = {
  "chat-find-results.json": readChatFindResults,
  "timeline-turns.json": readTimelineTurns,
  "turn-preview.json": readTurnPreview,
};

export const KIT_READERS: Record<string, (value: unknown) => unknown> = {
  ...WORKSPACE_READERS,
  ...USAGE_READERS,
  ...HUB_READERS,
  ...COMPOSER_READERS,
  ...FIND_READERS,
  ...ATTACHMENT_READERS,
  ...IMPORT_READERS,
  ...BOOKMARK_READERS,
  ...CHECKPOINT_READERS,
  ...REWIND_READERS,
  ...PROJECT_SEARCH_READERS,
  ...PULL_REQUEST_READERS,
  ...FILE_READERS,
  ...SCHEDULE_READERS,
  ...CHAT_GROUP_READERS,
  ...TERMINAL_READERS,
  ...DEVICE_READERS,
  ...AGENT_CLI_READERS,
  ...PREVIEW_READERS,
  ...AGENT_TOOLS_READERS,
  ...SHARE_READERS,
  ...ACP_READERS,
  ...HANDOFF_READERS,
  ...ACCOUNT_READERS,
  ...TRANSFER_READERS,
  ...WORKTREE_READERS,
};

const CREATE_OPTIONAL = ["harness", "project_id", "mode", "subagents"];

/* fields the contract lets a client omit */
export const OPTIONAL_FIELDS: Record<string, readonly string[]> = {
  ...DEVICE_OPTIONAL,
  "conversation-create.json": CREATE_OPTIONAL,
  "conversation-create-with-harness.json": CREATE_OPTIONAL,
  "conversation-create-in-project.json": CREATE_OPTIONAL,
  "event-conversation-created.json": ["project_id"],
  "event-conversation-created-in-project.json": ["project_id"],
  "conversation-archive.json": ["remove_worktree"],
  "command-steer-queued.json": ["expected_environment_id"],
  "block-page-active-run.json": ["active_run"],
  "chat-settings.json": [
    "subagents",
    "default_model",
    "permission_mode",
    "plan",
    "effort",
    "expected_settings_revision",
  ],
  "reply-usage-summary.json": ["partial_runs"],
  "reply-usage-limits.json": ["source", "accounts", "account_id"],
  "reply-chat-usage.json": ["context"],
  "project-create.json": ["default_harness"],
  "project-open.json": ["name", "default_harness"],
  "project-clone.json": ["name", "default_harness"],
  "project-update.json": ["name", "default_harness", "references"],
  "publish-request.json": ["message", "confirmed"],
  "publish-request-confirmed.json": ["message", "confirmed"],
  "git-commit-request.json": ["message", "files", "confirmed", "branch_off"],
  "git-push-request.json": ["confirmed", "branch_off"],
  "git-pr-request.json": ["title", "body"],
  "git-merge-request.json": ["confirmed", "method"],
  "git-merge-request-squash.json": ["confirmed", "method"],
  "reply-error-hook-failed.json": ["detail"],
  "reply-git-action-queued.json": ["queued"],
  "reply-git-action.json": ["queued"],
  ...ATTACHMENT_OPTIONAL,
  ...BOOKMARK_OPTIONAL,
  "reply-error-gh-rate-limited.json": ["reset_at"],
  ...FILE_OPTIONAL,
  ...REWIND_OPTIONAL,
  ...CHAT_GROUP_OPTIONAL,
  ...SHARE_OPTIONAL,
  ...ACP_OPTIONAL,
  ...HANDOFF_OPTIONAL,
  ...ACCOUNT_OPTIONAL,
  ...TRANSFER_OPTIONAL,
  ...WORKTREE_OPTIONAL,
};
