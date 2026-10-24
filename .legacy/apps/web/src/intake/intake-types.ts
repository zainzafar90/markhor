// Wire contract of the loopback intake server (crates/intake, PROTOCOL §10)
// and the client's classified outcomes. Types only, so the tests can import
// any module without runtime cross-module imports.

export type Snapshot = {
  harness: string;
  model: string;
  permission_policy_ref: string;
  workspace: string;
  settings_revision: number;
};

export type Receipt = {
  command_id: string;
  conversation_id: string;
  kind: string;
  fingerprint: string;
  origin_device: string;
  acceptance_state: string;
  queue_position: number;
  journal_generation: number;
  event_seq: number;
  resulting_revision: number;
  accepted_at: string;
  snapshot: Snapshot;
};

/**
 * `receipt` is frozen at acceptance; `status` is the mutable queue status;
 * `environment_id` names the environment that holds it.
 */
export type Accepted = {
  receipt: Receipt;
  status: string;
  replayed: boolean;
  environment_id: string;
};
export type EnvironmentInfo = { environment_id: string; journal_generation: number };
export type QueueEntry = { position: number; command_id: string; model: string; event_seq: number };
export type QueueView = {
  environment_id: string;
  conversation_id: string;
  journal_generation: number;
  watermark: number;
  entries: QueueEntry[];
};

/**
 * - `accepted`: a stored receipt; the caller still verifies it against the
 *   frozen intent.
 * - `unknown`: no readable reply, or a gateway/server error (5xx, 408, 429)
 *   that a proxy may emit after the server committed. It may or may not have
 *   been stored.
 * - `rejected`, `auth`: a readable refusal from the intake server for this
 *   attempt only.
 * - `environment_mismatch`: this server is a different environment and
 *   refused before any replay or append.
 */
export type SubmitOutcome =
  | { kind: "accepted"; accepted: Accepted }
  | { kind: "conflict" | "environment_mismatch"; message: string }
  | { kind: "rejected" | "auth"; status: number; message: string }
  | { kind: "unknown"; message: string };

/** `not_found` means "not stored yet": an in-flight POST may still commit. */
export type QueryOutcome =
  | { kind: "accepted"; accepted: Accepted }
  | { kind: "not_found" }
  | { kind: "auth" | "unavailable" | "unknown"; message: string };

export type ClientTarget = { apiOrigin: string; conversationId: string; key: string };
export type IntakeClient = {
  targetKey: string;
  environment(signal?: AbortSignal): Promise<EnvironmentInfo>;
  submit(body: string): Promise<SubmitOutcome>;
  query(commandId: string): Promise<QueryOutcome>;
  queue(signal?: AbortSignal): Promise<QueueView>;
};
