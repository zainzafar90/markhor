import {
  readAccountList,
  readAccountReply,
  readAddAccountRequest,
  readRemovedAccount,
  readRenameAccountRequest,
} from "./account-contract.ts";
import { readBlock } from "../run/block-contract.ts";
import { readConversationList } from "../conversation/conversation-contract.ts";
import { readEvent } from "../run/event-contract.ts";
import { readSwitchAgentReply, readSwitchAgentRequest } from "../transfer/handoff-contract.ts";
import { readLimitsReply } from "./usage-limits-contract.ts";

export const ACCOUNT_READERS: Record<string, (value: unknown) => unknown> = {
  "reply-account-list.json": readAccountList,
  "account-add-request.json": readAddAccountRequest,
  "account-add-request-folder.json": readAddAccountRequest,
  "account-rename-request.json": readRenameAccountRequest,
  "reply-account.json": readAccountReply,
  "reply-account-removed.json": readRemovedAccount,
  "switch-agent-request-account.json": readSwitchAgentRequest,
  "reply-switch-agent-account.json": readSwitchAgentReply,
  "block-agent-switch-account.json": (value) => readBlock(value, "block"),
  "reply-usage-limits-accounts.json": readLimitsReply,
  "conversation-list-account.json": readConversationList,
  "account-event-usage-limits-observed.json": readEvent,
  "account-event-conversation-created.json": readEvent,
  "account-event-conversation-agent-switched.json": readEvent,
};

export const ACCOUNT_OPTIONAL: Record<string, readonly string[]> = {
  "account-add-request.json": ["folder"],
  "account-add-request-folder.json": ["folder"],
  "switch-agent-request-account.json": ["acp_agent", "account", "model", "effort"],
  "reply-switch-agent-account.json": ["acp_agent", "account", "mode_note"],
  "block-agent-switch-account.json": ["acp_agent", "mode_note", "account"],
  "reply-usage-limits-accounts.json": ["source", "accounts", "account_id"],
  "conversation-list-account.json": ["started_by", "acp_agent", "pending_switch", "account_id"],
  "account-event-usage-limits-observed.json": ["account_id"],
  "account-event-conversation-created.json": ["project_id", "account_id"],
  "account-event-conversation-agent-switched.json": ["acp_agent", "account", "mode_note"],
};
