import { ACCOUNT_OPTIONAL, ACCOUNT_READERS } from "./agent/account-fixture-kit.ts";
import { ACP_OPTIONAL, ACP_READERS } from "./agent/acp-fixture-kit.ts";
import { AGENT_TOOLS_READERS } from "./agent/agent-tools-fixture-kit.ts";
import { AGENT_CLI_READERS } from "./agent/agent-cli-fixture-kit.ts";
import { BACKGROUND_READERS } from "./background/background-tasks-fixture-kit.ts";
import { IDLE_COMPACTION_READERS } from "./cache/idle-compaction-fixture-kit.ts";
import { SHELF_OPTIONAL, SHELF_READERS } from "./cache/shelf-fixture-kit.ts";
import { ATTACHMENT_OPTIONAL, ATTACHMENT_READERS } from "./workspace/attachment-fixture-kit.ts";
import { readBlock } from "./run/block-contract.ts";
import { CHAT_GROUP_OPTIONAL, CHAT_GROUP_READERS } from "./conversation/chat-group-fixture-kit.ts";
import { BOOKMARK_OPTIONAL, BOOKMARK_READERS } from "./conversation/bookmark-fixture-kit.ts";
import { CHECKPOINT_READERS } from "./transfer/checkpoint-fixture-kit.ts";
import { readBrowsePage } from "./workspace/browse-contract.ts";
import { readChatFindResults } from "./conversation/chat-find-contract.ts";
import { readChatSettings, readChatSettingsReply } from "./conversation/chat-settings-contract.ts";
import { COMPOSER_READERS } from "./run/composer-fixture-kit.ts";
import {
  readArchiveConversation,
  readArchiveReply,
} from "./conversation/conversation-archive-contract.ts";
import { readCreateConversation } from "./conversation/conversation-contract.ts";
import { FILE_OPTIONAL, FILE_READERS } from "./workspace/file-fixture-kit.ts";
import { HANDOFF_OPTIONAL, HANDOFF_READERS } from "./transfer/handoff-fixture-kit.ts";
import { IMPORT_READERS } from "./transfer/import-fixture-kit.ts";
import { readMarkChange, readMarksReply } from "./conversation/conversation-marks-contract.ts";
import {
  readGitActionReply,
  readGitBranchBody,
  readGitSyncBody,
  readGitCommitBody,
  readGitMergeOptions,
  readGitPrBody,
  readGitPushBody,
} from "./git/git-action-contract.ts";
import { readDiffReply, readPublishBody, readPublishReply } from "./git/git-contract.ts";
import { readGitBranchList, readGitStatusReply } from "./git/git-status-contract.ts";
import { readPairClaim, readPairedDevice, readPeerList } from "./conversation/hub-contract.ts";
import { CONVERSATION_OPTIONAL } from "./conversation/conversation-fixture-kit.ts";
import { readModelsReply } from "./agent/model-list-contract.ts";
import {
  PROJECT_SEARCH_OPTIONAL,
  PROJECT_SEARCH_READERS,
} from "./workspace/project-search-fixture-kit.ts";
import { PROJECT_ICON_READERS } from "../projects/icon/project-icon-fixture-kit.ts";
import { PULL_REQUEST_READERS } from "./git/pull-request-fixture-kit.ts";
import { readEditCommand, readMoveCommand, readSteerQueued } from "./run/queue-edit-contract.ts";
import {
  readCloneProject,
  readCreateProject,
  readOpenProject,
  readProjectList,
  readProjectReply,
  readUpdateProject,
} from "./workspace/project-contract.ts";
import { REWIND_OPTIONAL, REWIND_READERS } from "./transfer/rewind-fixture-kit.ts";
import { SHARE_OPTIONAL, SHARE_READERS } from "./transfer/share-fixture-kit.ts";
import { PREVIEW_READERS } from "./workspace/preview-fixture-kit.ts";
import { DEVICE_OPTIONAL, DEVICE_READERS } from "./workspace/device-fixture-kit.ts";
import { TERMINAL_READERS } from "./workspace/terminal-fixture-kit.ts";
import { readTimelineTurns, readTurnPreview } from "./conversation/timeline-contract.ts";
import { SCHEDULE_OPTIONAL, SCHEDULE_READERS } from "./schedule/schedule-fixture-kit.ts";
import { TOOL_READERS } from "./run/tool-fixture-kit.ts";
import { TRANSFER_OPTIONAL, TRANSFER_READERS } from "./transfer/transfer-fixture-kit.ts";
import { readLimitsReply } from "./agent/usage-limits-contract.ts";
import { readChatUsageReply, readUsageSummaryReply } from "./agent/usage-summary-contract.ts";
import { readRemoveWorktreeReply, readWorktreeList } from "./git/worktree-contract.ts";
import { GIT_MERGE_OPTIONAL, GIT_MERGE_READERS } from "./git/git-merge-fixture-kit.ts";
import { WORKTREE_OPTIONAL, WORKTREE_READERS } from "./git/worktree-fixture-kit.ts";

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
  "project-update-defaults.json": readUpdateProject,
  "publish-request.json": readPublishBody,
  "publish-request-confirmed.json": readPublishBody,
  "git-commit-request.json": readGitCommitBody,
  "git-push-request.json": readGitPushBody,
  "git-sync-request.json": readGitSyncBody,
  "git-pr-request.json": readGitPrBody,
  "reply-git-merge-options.json": readGitMergeOptions,
  "git-branch-request.json": readGitBranchBody,
  "reply-git-action.json": readGitActionReply,
  "reply-git-action-queued.json": readGitActionReply,
  "reply-git-branches.json": readGitBranchList,
  "reply-git-status.json": readGitStatusReply,
  "reply-git-status-detached.json": readGitStatusReply,
  "reply-git-status-submodule.json": readGitStatusReply,
  "reply-archive.json": readArchiveReply,
  "reply-diff.json": readDiffReply,
  "reply-project.json": readProjectReply,
  "reply-project-defaults.json": readProjectReply,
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
  ...PROJECT_ICON_READERS,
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
  ...GIT_MERGE_READERS,
  ...BACKGROUND_READERS,
  ...IDLE_COMPACTION_READERS,
  ...SHELF_READERS,
};

/* fields the contract lets a client omit */
export const OPTIONAL_FIELDS: Record<string, readonly string[]> = {
  ...DEVICE_OPTIONAL,
  ...CONVERSATION_OPTIONAL,
  ...SHELF_OPTIONAL,
  "command-steer-queued.json": ["expected_environment_id"],
  "block-page-active-run.json": ["active_run"],
  "block-approval.json": ["can_allow_session"],
  "event-run-tool-call.json": ["facts"],
  "event-run-approval-requested.json": ["can_allow_session"],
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
  "reply-chat-usage.json": ["context", "mcp_servers"],
  "project-create.json": ["default_harness"],
  "project-open.json": ["name", "default_harness"],
  "project-clone.json": ["name", "default_harness", "parent_path"],
  "project-update.json": ["name", "default_harness", "references"],
  "project-update-defaults.json": [
    "name",
    "default_harness",
    "references",
    "default_acp_agent",
    "default_account_id",
  ],
  "publish-request.json": ["message", "confirmed"],
  "publish-request-confirmed.json": ["message", "confirmed"],
  "git-commit-request.json": ["message", "files", "confirmed", "branch_off"],
  "git-push-request.json": ["confirmed", "branch_off"],
  "git-pr-request.json": ["title", "body"],
  "reply-git-status-submodule.json": ["submodule"],
  "reply-error-hook-failed.json": ["detail"],
  "reply-git-action-queued.json": ["queued"],
  "reply-git-action.json": ["queued"],
  ...ATTACHMENT_OPTIONAL,
  ...BOOKMARK_OPTIONAL,
  "reply-error-gh-rate-limited.json": ["reset_at"],
  ...FILE_OPTIONAL,
  ...PROJECT_SEARCH_OPTIONAL,
  ...REWIND_OPTIONAL,
  ...CHAT_GROUP_OPTIONAL,
  ...SHARE_OPTIONAL,
  ...ACP_OPTIONAL,
  ...HANDOFF_OPTIONAL,
  ...ACCOUNT_OPTIONAL,
  ...TRANSFER_OPTIONAL,
  ...WORKTREE_OPTIONAL,
  ...SCHEDULE_OPTIONAL,
  ...GIT_MERGE_OPTIONAL,
};
