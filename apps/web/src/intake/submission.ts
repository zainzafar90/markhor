// Submission lifecycle for one user intention: (1) text is frozen into an exact body under a
// new command ID, bound to the server environment (`expected_environment_id`, enforced by the
// server), fingerprinted and saved durably; if saving fails nothing is sent. (2) Every retry
// reuses that ID and those bytes. (3) Only a receipt matching environment, conversation, kind
// and fingerprint confirms it. Nothing here sends without explicit user input.

import type { Accepted, IntakeClient, QueryOutcome, SubmitOutcome } from "./intake-types";
import type { PendingRecord, PendingStore } from "./pending-types";

/** Target plus the environment the server reported when the intent was frozen. */
export type Binding = { targetKey: string; conversationId: string; environmentId: string };
export type SubmissionDeps = { store: PendingStore; client: IntakeClient; environmentId: string };

export const MAX_TEXT_BYTES = 32 * 1024;
const KIND = "queue_next";
const CONFLICT =
  "The server holds a different message under this ID. Your text is kept here; nothing was resent.";

/** PROTOCOL §10: SHA-256 of the fixed-order array; nulls are absent overrides. */
export async function intentFingerprint(
  conversationId: string,
  kind: string,
  text: string,
  model: string | null = null,
  policy: string | null = null,
): Promise<string> {
  const canonical = JSON.stringify(["zenro.submit.v1", conversationId, kind, text, model, policy]);
  const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(canonical));
  return [...new Uint8Array(digest)].map((b) => b.toString(16).padStart(2, "0")).join("");
}

export async function freezeIntent(
  binding: Binding,
  text: string,
  commandId: string = `web-${crypto.randomUUID()}`,
  now: number = Date.now(),
): Promise<PendingRecord> {
  return {
    v: 3,
    targetKey: binding.targetKey,
    conversationId: binding.conversationId,
    environmentId: binding.environmentId,
    commandId,
    body: JSON.stringify({
      command_id: commandId,
      kind: KIND,
      text,
      expected_environment_id: binding.environmentId,
    }),
    text,
    fingerprint: await intentFingerprint(binding.conversationId, KIND, text),
    createdAt: now,
    state: "unconfirmed",
    attempts: [],
    definiteAttempts: [],
    problem: null,
    receipt: null,
    status: null,
  };
}

/** Validates and durably records a new intention. Rejects before anything is sent. */
export async function recordIntent(
  store: PendingStore,
  binding: Binding,
  text: string,
): Promise<PendingRecord> {
  if (!text.trim()) throw new Error("Write a message first");
  if (new TextEncoder().encode(text).length > MAX_TEXT_BYTES) {
    throw new Error("Messages are limited to 32 KiB");
  }
  const record = store.save(await freezeIntent(binding, text));
  try {
    store.prune(binding.targetKey);
  } catch {
    // Pruning only trims settled history; a failure must not block sending.
  }
  return record;
}

/** Sends (or resends) the frozen body under the same command ID. */
export async function send(deps: SubmissionDeps, record: PendingRecord): Promise<PendingRecord> {
  if (record.state !== "unconfirmed") return record;
  assertBound(deps, record);
  // Record the attempt before it leaves. Until a definite reply names this
  // attempt it may have been stored, even if the tab dies or another tab's
  // attempt gets refused.
  const attempt = crypto.randomUUID();
  const started = deps.store.save({
    ...record,
    attempts: [...record.attempts, attempt],
    problem: null,
  });
  const outcome = await deps.client.submit(started.body);
  return deps.store.save(applySubmit(started, outcome, attempt));
}

/** Asks the server whether it holds this command. Never sends a command. */
export async function check(deps: SubmissionDeps, record: PendingRecord): Promise<PendingRecord> {
  if (record.state !== "unconfirmed") return record;
  assertBound(deps, record);
  const outcome = await deps.client.query(record.commandId);
  return deps.store.save(applyQuery(record, outcome));
}

function assertBound(deps: SubmissionDeps, record: PendingRecord): void {
  if (record.targetKey !== deps.client.targetKey) {
    throw new Error("This message belongs to a different server or conversation");
  }
  if (record.environmentId !== deps.environmentId) {
    throw new Error("This message belongs to a different server environment; it was not sent");
  }
}

/** Why a receipt does not belong to this frozen intent, or null if it does. */
export function receiptMismatch(
  record: PendingRecord,
  accepted: Accepted,
): "environment" | "other_command" | "intent" | null {
  const r = accepted.receipt;
  if (accepted.environment_id !== record.environmentId) return "environment";
  if (r.command_id !== record.commandId) return "other_command";
  const sameIntent =
    r.conversation_id === record.conversationId &&
    r.kind === KIND &&
    r.fingerprint === record.fingerprint;
  return sameIntent ? null : "intent";
}

function settle(record: PendingRecord, definite: PendingRecord, accepted: Accepted): PendingRecord {
  switch (receiptMismatch(record, accepted)) {
    case null:
      return {
        ...definite,
        state: "accepted",
        receipt: accepted.receipt,
        status: accepted.status,
        problem: null,
      };
    case "intent":
      return { ...definite, state: "conflict", problem: CONFLICT };
    case "environment":
      return {
        ...record,
        problem: "The reply came from a different server environment; not confirmed.",
      };
    case "other_command":
      return { ...record, problem: "The server answered for a different command; not confirmed." };
  }
}

/**
 * `attempt` is the attempt this outcome answers. A refusal of any kind
 * answers only that attempt, so it never settles the command (see
 * PendingState); only server proof does.
 */
export function applySubmit(
  record: PendingRecord,
  outcome: SubmitOutcome,
  attempt: string,
): PendingRecord {
  const definite = { ...record, definiteAttempts: [...record.definiteAttempts, attempt] };
  switch (outcome.kind) {
    case "accepted":
      return settle(record, definite, outcome.accepted);
    case "conflict":
      return { ...definite, state: "conflict", problem: CONFLICT };
    case "environment_mismatch":
      return {
        ...definite,
        problem: `Not sent here: ${outcome.message}. It belongs to the environment it was written for.`,
      };
    case "rejected":
      return {
        ...definite,
        problem: `Refused (${outcome.status}): ${outcome.message}. An earlier or other-tab attempt may still have been stored, so this stays unconfirmed.`,
      };
    case "auth":
      return { ...definite, problem: `Not authorized (${outcome.message}). Check the token.` };
    case "unknown":
      return { ...record, problem: `${outcome.message}. It may or may not have been stored.` };
  }
}

export function applyQuery(record: PendingRecord, outcome: QueryOutcome): PendingRecord {
  switch (outcome.kind) {
    case "accepted":
      return settle(record, record, outcome.accepted);
    case "not_found":
      return {
        ...record,
        problem: "The server has no record of it yet. An earlier send could still arrive.",
      };
    case "auth":
      return { ...record, problem: `Not authorized (${outcome.message}). Check the token.` };
    case "unavailable":
    case "unknown":
      return { ...record, problem: `Could not check: ${outcome.message}.` };
  }
}
