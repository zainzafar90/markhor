// HTTP client for the loopback intake server (crates/intake, PROTOCOL §10). Only a stored
// receipt means "accepted"; a missing or unreadable reply is unknown, never success or failure.

import type { Accepted, ClientTarget, EnvironmentInfo, IntakeClient } from "./intake-types";
import type { QueueView, Receipt, Snapshot } from "./intake-types";

type Obj = Record<string, unknown>;
type Reply = { status: number; json: unknown } | { failed: string };

function obj(value: unknown, what: string): Obj {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error(`${what}: expected an object`);
  }
  return value as Obj;
}
function str(o: Obj, key: string): string {
  if (typeof o[key] !== "string") throw new Error(`${key}: expected a string`);
  return o[key];
}
function num(o: Obj, key: string): number {
  const value = o[key];
  if (typeof value === "number" && Number.isFinite(value)) return value;
  throw new Error(`${key}: expected a number`);
}

export function parseAccepted(value: unknown): Accepted {
  const o = obj(value, "reply");
  const r = obj(o.receipt, "receipt");
  const s = obj(r.snapshot, "snapshot");
  if (typeof o.replayed !== "boolean") throw new Error("replayed: expected a boolean");
  const snapshot: Snapshot = {
    harness: str(s, "harness"),
    model: str(s, "model"),
    permission_policy_ref: str(s, "permission_policy_ref"),
    workspace: str(s, "workspace"),
    settings_revision: num(s, "settings_revision"),
  };
  const receipt: Receipt = {
    command_id: str(r, "command_id"),
    conversation_id: str(r, "conversation_id"),
    kind: str(r, "kind"),
    fingerprint: str(r, "fingerprint"),
    origin_device: str(r, "origin_device"),
    acceptance_state: str(r, "acceptance_state"),
    queue_position: num(r, "queue_position"),
    journal_generation: num(r, "journal_generation"),
    event_seq: num(r, "event_seq"),
    resulting_revision: num(r, "resulting_revision"),
    accepted_at: str(r, "accepted_at"),
    snapshot,
  };
  return {
    receipt,
    status: str(o, "status"),
    replayed: o.replayed,
    environment_id: str(o, "environment_id"),
  };
}

export function parseEnvironment(value: unknown): EnvironmentInfo {
  const o = obj(value, "environment");
  return {
    environment_id: str(o, "environment_id"),
    journal_generation: num(o, "journal_generation"),
  };
}

/** Entries are returned in server queue-position order. */
export function parseQueueView(value: unknown): QueueView {
  const o = obj(value, "queue");
  if (!Array.isArray(o.entries)) throw new Error("entries: expected an array");
  const entries = o.entries
    .map((raw: unknown) => obj(raw, "entry"))
    .map((e: Obj) => ({
      position: num(e, "position"),
      command_id: str(e, "command_id"),
      model: str(e, "model"),
      event_seq: num(e, "event_seq"),
    }))
    .toSorted((a, b) => a.position - b.position);
  return {
    environment_id: str(o, "environment_id"),
    conversation_id: str(o, "conversation_id"),
    journal_generation: num(o, "journal_generation"),
    watermark: num(o, "watermark"),
    entries,
  };
}

function errorText(json: unknown, status: number): { code: string; message: string } {
  const o = typeof json === "object" && json !== null ? (json as Obj) : {};
  const code = typeof o.error === "string" ? o.error : `http_${status}`;
  const message =
    typeof o.message === "string" && o.message ? o.message : code.replaceAll("_", " ");
  return { code, message };
}

function acceptedOrUnknown(json: unknown) {
  try {
    return { kind: "accepted" as const, accepted: parseAccepted(json) };
  } catch {
    return { kind: "unknown" as const, message: "The server reply could not be read" };
  }
}

export function createIntakeClient(options: {
  target: ClientTarget;
  token: string;
  fetch?: typeof fetch;
  timeoutMs?: number;
}): IntakeClient {
  const { target, token } = options;
  const fetchImpl = options.fetch ?? globalThis.fetch.bind(globalThis);
  const timeoutMs = options.timeoutMs ?? 12_000;
  const conversation = encodeURIComponent(target.conversationId);

  async function request(
    method: string,
    path: string,
    body?: string,
    signal?: AbortSignal,
  ): Promise<Reply> {
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), timeoutMs);
    const onAbort = () => controller.abort();
    signal?.addEventListener("abort", onAbort);
    const headers: Record<string, string> = { Authorization: `Bearer ${token}` };
    if (body !== undefined) headers["Content-Type"] = "application/json";
    try {
      const response = await fetchImpl(`${target.apiOrigin}${path}`, {
        method,
        headers,
        body,
        signal: controller.signal,
        credentials: "omit",
        cache: "no-store",
        redirect: "error",
      });
      const text = await response.text();
      let json: unknown = null;
      try {
        json = text ? JSON.parse(text) : null;
      } catch {
        json = null;
      }
      return { status: response.status, json };
    } catch {
      const timedOut = controller.signal.aborted && !signal?.aborted;
      return {
        failed: timedOut
          ? `No reply within ${Math.round(timeoutMs / 1000)} s`
          : "No reply received",
      };
    } finally {
      clearTimeout(timer);
      signal?.removeEventListener("abort", onAbort);
    }
  }

  async function read<T>(path: string, parse: (v: unknown) => T, signal?: AbortSignal): Promise<T> {
    const reply = await request("GET", path, undefined, signal);
    if ("failed" in reply) throw new Error(reply.failed);
    if (reply.status !== 200) throw new Error(errorText(reply.json, reply.status).message);
    return parse(reply.json);
  }

  return {
    targetKey: target.key,
    async submit(body) {
      const reply = await request("POST", `/v1/conversations/${conversation}/commands`, body);
      if ("failed" in reply) return { kind: "unknown", message: reply.failed };
      const { status, json } = reply;
      if (status === 200 || status === 201) return acceptedOrUnknown(json);
      const { code, message } = errorText(json, status);
      if (status === 409 && code === "command_id_conflict") return { kind: "conflict", message };
      if (status === 409 && code === "environment_mismatch") {
        return { kind: "environment_mismatch", message };
      }
      if (status === 401 || status === 403) return { kind: "auth", status, message };
      // A gateway or server error can follow an upstream commit: not proof.
      if (status >= 500 || status === 408 || status === 429) {
        return { kind: "unknown", message: `Server error (${status}): ${message}` };
      }
      if (status >= 400) return { kind: "rejected", status, message };
      return { kind: "unknown", message: `Unexpected reply (${status})` };
    },
    async query(commandId) {
      const reply = await request("GET", `/v1/commands/${encodeURIComponent(commandId)}`);
      if ("failed" in reply) return { kind: "unknown", message: reply.failed };
      if (reply.status === 200) return acceptedOrUnknown(reply.json);
      if (reply.status === 404) return { kind: "not_found" };
      const { message } = errorText(reply.json, reply.status);
      if (reply.status === 401 || reply.status === 403) return { kind: "auth", message };
      return { kind: "unavailable", message };
    },
    environment: (signal) => read("/v1/environment", parseEnvironment, signal),
    queue: (signal) => read(`/v1/conversations/${conversation}/queue`, parseQueueView, signal),
  };
}
