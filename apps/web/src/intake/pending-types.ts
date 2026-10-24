// Shapes of the durable pending record and its store (types only, so any
// module can import them without a runtime cross-module import).

import type { Receipt } from "./intake-types";

/**
 * - `unconfirmed`: the server may or may not hold it. Never dropped.
 * - `accepted`: a receipt matching the frozen intent exists (queued, not run).
 * - `conflict`: the server holds a different intent under this ID.
 *
 * There is deliberately no "rejected" state. A refusal answers one attempt;
 * another attempt (possibly from another tab, whose write may have been lost
 * to an overlapping localStorage write) could still have been stored. Only
 * server proof, a matching receipt or a same-ID conflict, settles a command.
 */
export type PendingState = "unconfirmed" | "accepted" | "conflict";

export type PendingRecord = {
  v: 3;
  targetKey: string;
  conversationId: string;
  /** Environment the intent was frozen for; the body carries it as a precondition. */
  environmentId: string;
  commandId: string;
  /** Exact JSON request body. Every attempt sends these same bytes. */
  body: string;
  text: string;
  /** Server fingerprint of the frozen intent (PROTOCOL §10), computed locally. */
  fingerprint: string;
  /** Local clock, for display only; server order comes from the receipt. */
  createdAt: number;
  state: PendingState;
  /** Send attempts seen by this browser (informational; never authoritative). */
  attempts: string[];
  /** Attempts that got a readable reply (informational; never settles a command). */
  definiteAttempts: string[];
  problem: string | null;
  receipt: Receipt | null;
  status: string | null;
};

export type KeyValueStorage = Pick<
  Storage,
  "getItem" | "setItem" | "removeItem" | "key" | "length"
>;

export type PendingStore = {
  /** Writes and reads back the record; throws StorageUnavailable on failure. */
  save(record: PendingRecord): PendingRecord;
  list(targetKey: string): PendingRecord[];
  /** Command IDs stored for this target whose record cannot be read. */
  unreadable(targetKey: string): string[];
  get(targetKey: string, commandId: string): PendingRecord | null;
  /**
   * Forget a record only if the *currently stored* copy is server-settled
   * (accepted or conflict). Returns whether it was removed.
   */
  dismiss(record: PendingRecord): boolean;
  prune(targetKey: string): void;
};
