import { parseJsonText } from "../contract/contract-reader.ts";
import {
  readCreateChatGroup,
  type CreateChatGroup,
} from "../contract/chat-group-request-contract.ts";
import type { StorageLike } from "../send/send-record.ts";

export type PendingGroup =
  | { kind: "none" }
  | { kind: "found"; request: CreateChatGroup }
  | { kind: "broken"; reason: string };

function keyFor(conversationId: string): string {
  return `zenro.fan-out.v1:${conversationId}`;
}

/* throws when storage is full or blocked */
export function savePending(
  storage: Pick<StorageLike, "setItem">,
  conversationId: string,
  request: CreateChatGroup,
): void {
  storage.setItem(keyFor(conversationId), JSON.stringify(request));
}

export function readPending(
  storage: Pick<StorageLike, "getItem">,
  conversationId: string,
): PendingGroup {
  const raw = storage.getItem(keyFor(conversationId));

  if (raw === null) {
    return { kind: "none" };
  }

  const parsed = parseJsonText(readCreateChatGroup, raw);

  return parsed.ok
    ? { kind: "found", request: parsed.value }
    : { kind: "broken", reason: parsed.error };
}

export function clearPending(
  storage: Pick<StorageLike, "removeItem">,
  conversationId: string,
): void {
  storage.removeItem(keyFor(conversationId));
}
