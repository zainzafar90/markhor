import { readBlock } from "../run/block-contract.ts";
import {
  readPreviewTransferRequest,
  readStartTransferRequest,
  readTransferView,
} from "./transfer-contract.ts";
import { readTransferPreview } from "./transfer-preview-contract.ts";
import { readChatMove } from "./transfer-link-contract.ts";

export const TRANSFER_READERS: Record<string, (value: unknown) => unknown> = {
  "transfer-preview-request.json": readPreviewTransferRequest,
  "transfer-start-request.json": readStartTransferRequest,
  "transfer-preview-request-account.json": readPreviewTransferRequest,
  "transfer-start-request-account.json": readStartTransferRequest,
  "reply-transfer-preview-accounts.json": readTransferPreview,
  "reply-transfer-view-account.json": readTransferView,
  "reply-transfer-preview.json": readTransferPreview,
  "reply-transfer-preview-refused.json": readTransferPreview,
  "reply-transfer-preview-too-long.json": readTransferPreview,
  "reply-transfer-view.json": readTransferView,
  "transfer-chat-move.json": (value) => readChatMove(value, "chat_move"),
  "transfer-chat-move-noted.json": (value) => readChatMove(value, "chat_move"),
  "block-agent-switch-moved.json": (value) => readBlock(value, "block"),
};

/* hub-to-machine steps; the web never calls them */
export const TRANSFER_SERVER_ONLY: readonly string[] = [
  "transfer-source-facts.json",
  "transfer-target-query.json",
  "transfer-target-query-account.json",
  "transfer-target-facts.json",
  "transfer-target-facts-accounts.json",
  "transfer-locked.json",
  "transfer-locked-sealed.json",
  "transfer-blocks-page.json",
  "transfer-begin-inbox.json",
  "transfer-begin-inbox-account.json",
  "transfer-stage-blocks.json",
  "transfer-commit-inbox.json",
  "transfer-finish-move.json",
  "transfer-lock-request.json",
  "reply-transfer-inbox.json",
  "reply-transfer-inbox-files.json",
];

export const TRANSFER_OPTIONAL: Record<string, readonly string[]> = {
  "transfer-preview-request-account.json": ["target_account"],
  "transfer-start-request-account.json": ["target_account"],
  "reply-transfer-preview-accounts.json": ["target_accounts"],
  "reply-transfer-view-account.json": ["target_account"],
  "transfer-chat-move-noted.json": ["branch_note"],
  "transfer-chat-move.json": ["branch_note"],
  "block-agent-switch-moved.json": ["acp_agent", "mode_note", "moved_from"],
  "event-conversation-moved-in.json": ["acp_agent", "mode_note", "moved_from"],
};
