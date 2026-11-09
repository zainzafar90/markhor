import { writeKey } from "../settings/device-setting-store.ts";
import { ACTIONS } from "./shortcut-actions.ts";
import { mirrorToFile } from "../settings/shortcuts-file-mirror.ts";

export const SHORTCUTS_KEY = "markhor.shortcuts";

export const UNREADABLE = "Saved shortcuts could not be read";

export const NOT_SAVED = "This browser would not save the shortcut";

export type ShortcutStorage = Pick<Storage, "getItem" | "setItem" | "removeItem">;

/* only changed actions; null is unassigned */
export type Saved = Record<string, string | null>;

export type Read =
  | { kind: "saved"; saved: Saved; invalid: string[]; knownActions?: string[] }
  | { kind: "bad"; reason: string };

export type Written = { ok: true } | { ok: false; reason: string };

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function splitSaved(record: Record<string, unknown>): { saved: Saved; invalid: string[] } {
  const saved: Saved = {};
  const invalid: string[] = [];

  for (const [id, value] of Object.entries(record)) {
    if (value === null || typeof value === "string") {
      saved[id] = value;
    } else {
      invalid.push(id);
    }
  }

  return { saved, invalid };
}

export function readSaved(storage: ShortcutStorage | null): Read {
  try {
    const raw = storage?.getItem(SHORTCUTS_KEY) ?? null;

    if (raw === null) {
      return { kind: "saved", saved: {}, invalid: [] };
    }

    const parsed: unknown = JSON.parse(raw);

    if (!isRecord(parsed)) {
      return { kind: "bad", reason: UNREADABLE };
    }

    if ("bindings" in parsed) {
      const { bindings, knownActions } = parsed;

      if (
        !isRecord(bindings) ||
        !Array.isArray(knownActions) ||
        !knownActions.every((id): id is string => typeof id === "string")
      ) {
        return { kind: "bad", reason: UNREADABLE };
      }

      return { kind: "saved", ...splitSaved(bindings), knownActions };
    }

    return { kind: "saved", ...splitSaved(parsed) };
  } catch (error) {
    console.warn("markhor: shortcuts unreadable", error);
    return { kind: "bad", reason: UNREADABLE };
  }
}

/* an empty set removes the key */
export function writeSaved(storage: ShortcutStorage, saved: Saved): Written {
  const value =
    Object.keys(saved).length === 0
      ? null
      : JSON.stringify({
          bindings: saved,
          knownActions: ACTIONS.map((action) => action.id),
        });

  if (!writeKey(storage, SHORTCUTS_KEY, value)) {
    return { ok: false, reason: NOT_SAVED };
  }

  /* a kept empty file stops stale reseeding */
  mirrorToFile(value ?? "{}");
  return { ok: true };
}
