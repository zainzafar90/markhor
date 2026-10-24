// Target binding: which intake server and conversation this tab talks to.
// The intake server binds loopback only, so anything else is refused before
// a token could be sent. Only these non-secret fields are ever persisted.

import type { KeyValueStorage } from "./pending-store";

export type Target = { apiOrigin: string; conversationId: string; key: string };
export type TargetCheck = { ok: true; target: Target } | { ok: false; problem: string };
export type SavedTarget = { apiBase: string; conversationId: string };

const LOOPBACK_HOSTS = new Set(["127.0.0.1", "localhost", "[::1]"]);
const CONVERSATION_ID = /^[A-Za-z0-9._:/-]{1,128}$/;
const SAVED_TARGET_KEY = "zenro.intake.v1.target";

export const DEFAULT_TARGET: SavedTarget = {
  apiBase: "http://127.0.0.1:7411",
  conversationId: "conv-browser",
};

export function checkTarget(apiBase: string, conversationId: string): TargetCheck {
  const raw = apiBase.trim();
  let url: URL;
  try {
    url = new URL(raw);
  } catch {
    return { ok: false, problem: "Enter a full address, for example http://127.0.0.1:7411" };
  }
  if (url.protocol !== "http:") {
    return { ok: false, problem: "Only http:// servers on this computer are supported for now" };
  }
  if (!LOOPBACK_HOSTS.has(url.hostname)) {
    return { ok: false, problem: "Use 127.0.0.1, localhost or [::1]; this server is local only" };
  }
  if (url.username || url.password) {
    return { ok: false, problem: "The address must not contain a user name or password" };
  }
  if (raw.includes("?") || raw.includes("#")) {
    return { ok: false, problem: "The address must not contain ? or # parts" };
  }
  if (url.pathname !== "/") {
    return { ok: false, problem: "Use the server address without a path" };
  }
  const conversation = conversationId.trim();
  if (!CONVERSATION_ID.test(conversation)) {
    return { ok: false, problem: "Conversation IDs use letters, digits and - _ . : / (up to 128)" };
  }
  const apiOrigin = url.origin;
  return {
    ok: true,
    target: { apiOrigin, conversationId: conversation, key: `${apiOrigin}|${conversation}` },
  };
}

export function loadSavedTarget(storage: KeyValueStorage): SavedTarget {
  try {
    const raw = storage.getItem(SAVED_TARGET_KEY);
    const parsed: unknown = raw ? JSON.parse(raw) : null;
    if (typeof parsed === "object" && parsed !== null) {
      const o = parsed as Record<string, unknown>;
      if (typeof o.apiBase === "string" && typeof o.conversationId === "string") {
        return { apiBase: o.apiBase, conversationId: o.conversationId };
      }
    }
  } catch {
    // Unreadable settings fall back to the defaults below.
  }
  return DEFAULT_TARGET;
}

/** Stores only the address and conversation; never the device token. */
export function saveTarget(storage: KeyValueStorage, target: SavedTarget): void {
  try {
    storage.setItem(SAVED_TARGET_KEY, JSON.stringify(target));
  } catch {
    // Remembering the address is a convenience; failing to is harmless.
  }
}
