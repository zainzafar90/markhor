// Durable record of every intention this browser has submitted. One storage
// key per command, so two tabs never rewrite a shared list. Unresolved
// records are never pruned, unreadable ones are reported (never silently
// dropped), and tokens are never stored here.

import type { KeyValueStorage, PendingRecord, PendingStore } from "./pending-types";

// Type-only re-export (erased at runtime) so callers keep one import site.
export type { KeyValueStorage, PendingRecord, PendingState, PendingStore } from "./pending-types";

export const RECORD_VERSION = 3;

export class StorageUnavailable extends Error {}

/** Used when the browser refuses localStorage: reads are empty, writes fail. */
export const UNAVAILABLE_STORAGE: KeyValueStorage = {
  length: 0,
  key: () => null,
  getItem: () => null,
  setItem: () => {
    throw new StorageUnavailable("Browser storage is unavailable");
  },
  removeItem: () => undefined,
};

export const RETAINED_SETTLED = 100;
const PREFIX = "zenro.intake.v1.cmd.";

function targetPrefix(targetKey: string): string {
  return `${PREFIX}${encodeURIComponent(targetKey)}.`;
}
function keyFor(targetKey: string, commandId: string): string {
  return `${targetPrefix(targetKey)}${commandId}`;
}

type Obj = Record<string, unknown>;
// Required fields: a `#` prefix marks a finite number, any other name a string.
const RECORD = "targetKey conversationId environmentId commandId body text fingerprint #createdAt";
// As the server freezes a receipt (PROTOCOL §10), mirroring intake-api's parseAccepted.
const RECEIPT = `command_id conversation_id kind fingerprint origin_device acceptance_state
  accepted_at #queue_position #journal_generation #event_seq #resulting_revision`;
const SNAPSHOT = "harness model permission_policy_ref workspace #settings_revision";
/** The only kind this client freezes; its fingerprint is computed over it. */
const KIND = "queue_next";

const isObj = (v: unknown): v is Obj => typeof v === "object" && v !== null && !Array.isArray(v);
const has = (v: Obj, field: string) =>
  field.startsWith("#") ? Number.isFinite(v[field.slice(1)]) : typeof v[field] === "string";
const shaped = (v: unknown, fields: string): v is Obj =>
  isObj(v) && fields.split(/\s+/).every((field) => has(v, field));
const isStringArray = (v: unknown) => Array.isArray(v) && v.every((s) => typeof s === "string");
const nullableString = (v: unknown) => v === null || typeof v === "string";

/**
 * The frozen body must be byte for byte what `freezeIntent` emits for this
 * record: exactly these four fields, in this order. Any extra (for example a
 * model or permission-policy override, which the server would honour and
 * queue) or reordered field makes the record unreadable.
 */
function bodyMatches(r: Obj): boolean {
  const { commandId, text, environmentId } = r;
  const frozen = {
    command_id: commandId,
    kind: KIND,
    text,
    expected_environment_id: environmentId,
  };
  return r.body === JSON.stringify(frozen);
}

/**
 * Trusted only if typed, under its own key, its body agrees with it, and a
 * receipt is present exactly when accepted and names this intent. Receipts
 * carry no environment: the reply's was checked before acceptance, and the
 * body binds the record's. Anything else is unreadable and left untouched.
 */
function isRecord(v: unknown, key: string): v is PendingRecord {
  if (!shaped(v, RECORD) || v.v !== RECORD_VERSION || !bodyMatches(v)) return false;
  if (keyFor(v.targetKey as string, v.commandId as string) !== key) return false;
  if (!isStringArray(v.attempts) || !isStringArray(v.definiteAttempts)) return false;
  if (!nullableString(v.problem) || !nullableString(v.status)) return false;
  const r = v.receipt;
  if (v.state === "unconfirmed" || v.state === "conflict") return r === null;
  return (
    v.state === "accepted" &&
    shaped(r, RECEIPT) &&
    shaped(r.snapshot, SNAPSHOT) &&
    r.command_id === v.commandId &&
    r.conversation_id === v.conversationId &&
    r.kind === KIND &&
    r.fingerprint === v.fingerprint
  );
}

const union = (a: readonly string[], b: readonly string[]) => [...new Set([...a, ...b])];

/** Settled by server proof: a matching receipt, or a different intent under our ID. */
const proven = (r: PendingRecord) => r.state === "accepted" || r.state === "conflict";

/**
 * Several tabs may write the same command key. localStorage read-merge-write
 * is not atomic across tabs, so a write can be lost. Safety therefore does not
 * depend on the merge:
 * - Nothing but server proof (`accepted`, `conflict`) settles a record.
 * - A server-proven state always wins over a stale unconfirmed copy.
 * - The frozen intent never changes.
 * The attempt sets are informational.
 */
export function mergeRecords(existing: PendingRecord | null, next: PendingRecord): PendingRecord {
  if (!existing) return next;
  const { body, text, fingerprint, conversationId, environmentId, createdAt } = existing;
  const frozen = { body, text, fingerprint, conversationId, environmentId, createdAt };
  const attempts = union(existing.attempts, next.attempts);
  const definiteAttempts = union(existing.definiteAttempts, next.definiteAttempts);
  const base = proven(existing) && !proven(next) ? existing : next;
  return { ...base, ...frozen, attempts, definiteAttempts };
}

export function createPendingStore(storage: KeyValueStorage): PendingStore {
  function readKey(key: string): PendingRecord | "unreadable" | null {
    try {
      const raw = storage.getItem(key);
      if (raw === null) return null;
      const parsed: unknown = JSON.parse(raw);
      return isRecord(parsed, key) ? parsed : "unreadable";
    } catch {
      return "unreadable";
    }
  }
  function read(key: string): PendingRecord | null {
    const result = readKey(key);
    return result === "unreadable" ? null : result;
  }

  function keys(targetKey: string): string[] {
    const all = Array.from({ length: storage.length }, (_, i) => storage.key(i));
    return all.filter((key): key is string => key?.startsWith(targetPrefix(targetKey)) === true);
  }

  function list(targetKey: string): PendingRecord[] {
    return keys(targetKey)
      .map(read)
      .filter((r): r is PendingRecord => r !== null && r.targetKey === targetKey)
      .toSorted((a, b) => a.createdAt - b.createdAt || a.commandId.localeCompare(b.commandId));
  }

  return {
    save(record) {
      const key = keyFor(record.targetKey, record.commandId);
      const existing = readKey(key);
      if (existing === "unreadable") {
        throw new StorageUnavailable("The saved copy cannot be read, so it was left untouched");
      }
      const merged = mergeRecords(existing, record);
      if (!isRecord(merged, key)) throw new StorageUnavailable("Refused to save an invalid record");
      const raw = JSON.stringify(merged);
      try {
        storage.setItem(key, raw);
      } catch (error) {
        throw new StorageUnavailable(error instanceof Error ? error.message : "Write failed");
      }
      const back = read(key);
      if (!back || back.commandId !== merged.commandId || back.body !== merged.body) {
        throw new StorageUnavailable("The saved copy could not be read back");
      }
      return back;
    },
    list,
    unreadable(targetKey) {
      const prefix = targetPrefix(targetKey);
      return keys(targetKey)
        .filter((key) => readKey(key) === "unreadable")
        .map((key) => key.slice(prefix.length));
    },
    get: (targetKey, commandId) => read(keyFor(targetKey, commandId)),
    dismiss(record) {
      // Judge the stored copy, never the caller's possibly stale one.
      const key = keyFor(record.targetKey, record.commandId);
      const current = read(key);
      if (!current || !proven(current)) return false;
      try {
        storage.removeItem(key);
        return true;
      } catch {
        return false; // a record that cannot be removed simply stays visible
      }
    },
    prune(targetKey) {
      const settled = list(targetKey).filter((r) => r.state === "accepted");
      for (const record of settled.slice(0, Math.max(0, settled.length - RETAINED_SETTLED))) {
        try {
          storage.removeItem(keyFor(record.targetKey, record.commandId));
        } catch {
          return;
        }
      }
    },
  };
}
