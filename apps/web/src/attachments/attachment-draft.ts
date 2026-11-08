import {
  readAttachmentRef,
  type AttachmentRef,
} from "../contract/workspace/attachment-contract.ts";
import { fail, parseJsonText } from "../contract/contract-reader.ts";
import type { StorageLike } from "../send/send-record.ts";

const PREFIX = "markhor.staged:";

function key(scope: string, conversationId: string): string {
  return `${PREFIX}${scope}:${conversationId}`;
}

function readRefs(value: unknown): AttachmentRef[] {
  if (!Array.isArray(value)) {
    return fail("staged", "expected array");
  }

  return value.map((item, index) => readAttachmentRef(item, `staged[${index}]`));
}

/* finished uploads only; per device */
export function readStagedDraft(
  storage: StorageLike,
  scope: string,
  conversationId: string,
): AttachmentRef[] {
  const raw = storage.getItem(key(scope, conversationId));

  if (raw === null) {
    return [];
  }

  const parsed = parseJsonText(readRefs, raw);

  if (!parsed.ok) {
    console.warn("markhor: staged attachments unreadable, dropped", parsed.error);
    storage.removeItem(key(scope, conversationId));
    return [];
  }

  return parsed.value;
}

export type StagedSave = { kind: "saved" } | { kind: "failed"; error: unknown };

export function saveStagedDraft(
  storage: StorageLike,
  scope: string,
  conversationId: string,
  refs: readonly AttachmentRef[],
): StagedSave {
  try {
    if (refs.length === 0) {
      storage.removeItem(key(scope, conversationId));
    } else {
      storage.setItem(key(scope, conversationId), JSON.stringify(refs));
    }

    return { kind: "saved" };
  } catch (error) {
    return { kind: "failed", error };
  }
}

/* drafts are a convenience; storage failures only warn */
export function writeStagedDraft(
  storage: StorageLike,
  scope: string,
  conversationId: string,
  refs: readonly AttachmentRef[],
): void {
  const saved = saveStagedDraft(storage, scope, conversationId, refs);

  if (saved.kind === "failed") {
    console.warn("markhor: staged attachments not saved", saved.error);
  }
}
