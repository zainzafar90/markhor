import { readUuid, type Reader } from "../contract-reader.ts";
import { readPendingSwitch, type PendingSwitch } from "../transfer/handoff-contract.ts";
import { readChatMove, type ChatMove } from "../transfer/transfer-link-contract.ts";

export function readStartedBy(summary: Reader): { started_by?: string } {
  if (summary.raw("started_by") === undefined) {
    return {};
  }

  return { started_by: readUuid(summary, "started_by") };
}

export function readPendingSwitchField(
  summary: Reader,
  path: string,
): { pending_switch?: PendingSwitch } {
  const pending = summary.raw("pending_switch");

  if (pending === undefined || pending === null) {
    return {};
  }

  return { pending_switch: readPendingSwitch(pending, `${path}.pending_switch`) };
}

export function readChatMoveField(summary: Reader, path: string): { chat_move?: ChatMove } {
  const link = summary.raw("chat_move");

  if (link === undefined || link === null) {
    return {};
  }

  return { chat_move: readChatMove(link, `${path}.chat_move`) };
}
