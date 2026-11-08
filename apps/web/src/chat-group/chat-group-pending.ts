import {
  readCreateChatGroup,
  type CreateChatGroup,
} from "../contract/conversation/chat-group-request-contract.ts";
import { createKeyedRecords, throwIfFailed, type SaveResult } from "../send/keyed-record-store.ts";
import type { StorageLike } from "../send/send-record.ts";

export type PendingGroup =
  | { kind: "none" }
  | { kind: "found"; request: CreateChatGroup }
  | { kind: "broken"; reason: string };

const pending = createKeyedRecords<CreateChatGroup>({
  prefix: "markhor.chat-group.v1:",
  read: readCreateChatGroup,
});

export function savePending(
  storage: Pick<StorageLike, "setItem">,
  conversationId: string,
  request: CreateChatGroup,
): SaveResult {
  return pending.save(storage, pending.key(conversationId), request);
}

export function readPending(
  storage: Pick<StorageLike, "getItem">,
  conversationId: string,
): PendingGroup {
  const stored = pending.get(storage, pending.key(conversationId));

  if (stored === null) {
    return { kind: "none" };
  }

  return stored.kind === "valid"
    ? { kind: "found", request: stored.record }
    : { kind: "broken", reason: stored.reason };
}

/* throws when storage is blocked */
export function clearPending(
  storage: Pick<StorageLike, "removeItem">,
  conversationId: string,
): void {
  throwIfFailed(pending.remove(storage, pending.key(conversationId)));
}

/* the compare view finds the request by group id */
export function savePendingFor(
  storage: Pick<StorageLike, "setItem">,
  openChatId: string,
  request: CreateChatGroup,
): SaveResult {
  const saved = savePending(storage, openChatId, request);

  return saved.kind === "saved" ? savePending(storage, request.group_id, request) : saved;
}

export function clearPendingFor(
  storage: Pick<StorageLike, "removeItem">,
  openChatId: string,
  request: CreateChatGroup,
): void {
  clearPending(storage, openChatId);
  clearPending(storage, request.group_id);
}
