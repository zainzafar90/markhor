// Test doubles for browser APIs and a small stateful model of the intake
// server contract (PROTOCOL §10): environment precondition first, then
// replay or conflict by fingerprint, then append. Faults can fire after the
// "commit", the case real clients cannot tell apart from no commit.
// Fingerprints use node:crypto, independent of the client's WebCrypto code.

import { createHash } from "node:crypto";

/** `options.failWrites` is read on every write, so a test can flip it mid-flow. */
export function memoryStorage(backing = new Map(), options = { failWrites: false }) {
  return {
    get length() {
      return backing.size;
    },
    key: (i) => [...backing.keys()][i] ?? null,
    getItem: (k) => (backing.has(k) ? backing.get(k) : null),
    setItem(k, v) {
      if (options.failWrites) throw new Error("QuotaExceededError: storage is full");
      backing.set(k, String(v));
    },
    removeItem: (k) => void backing.delete(k),
  };
}

export function serverFingerprint(conversationId, text, kind = "queue_next") {
  const canonical = JSON.stringify(["zenro.submit.v1", conversationId, kind, text, null, null]);
  return createHash("sha256").update(canonical).digest("hex");
}

/** A complete receipt as the intake server freezes it (PROTOCOL §10). */
export function fullReceipt(commandId, conversationId, fingerprint, position = 1) {
  return {
    command_id: commandId,
    conversation_id: conversationId,
    kind: "queue_next",
    fingerprint,
    origin_device: "mac",
    acceptance_state: "accepted",
    queue_position: position,
    journal_generation: 1,
    event_seq: position,
    resulting_revision: position,
    accepted_at: "2026-10-23T20:00:00.000Z",
    snapshot: {
      harness: "none (fixture)",
      model: "synthetic-fixture-model",
      permission_policy_ref: "policy:fixture",
      workspace: "/fixture/scratch",
      settings_revision: 1,
    },
  };
}

/** A frozen record settled by a complete receipt matching its own intent. */
export const acceptedRecord = (record, position = 1) => ({
  ...record,
  state: "accepted",
  receipt: fullReceipt(record.commandId, record.conversationId, record.fingerprint, position),
  status: "queued",
  problem: null,
});

const json = (status, body) =>
  new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
const error = (status, code, message = code) =>
  json(status, { error: code, message, acknowledged: false });

export function fakeIntakeServer({ environmentId = "env-a", conversationId = "conv-1" } = {}) {
  const state = { environmentId, commands: new Map(), faults: [], requests: [] };

  function accepted(command, replayed) {
    return {
      receipt: command.receipt,
      status: "queued",
      replayed,
      environment_id: state.environmentId,
    };
  }
  function store(commandId, text, conversation = conversationId) {
    const fingerprint = serverFingerprint(conversation, text);
    const receipt = fullReceipt(commandId, conversation, fingerprint, state.commands.size + 1);
    const command = { receipt, text };
    state.commands.set(commandId, command);
    return command;
  }

  function handlePost(url, body) {
    const conversation = decodeURIComponent(url.pathname.split("/")[3]);
    const sub = JSON.parse(body);
    if (sub.expected_environment_id && sub.expected_environment_id !== state.environmentId) {
      return error(
        409,
        "environment_mismatch",
        `this server is environment ${state.environmentId}`,
      );
    }
    const existing = state.commands.get(sub.command_id);
    if (existing) {
      const same = existing.receipt.fingerprint === serverFingerprint(conversation, sub.text);
      return same ? json(200, accepted(existing, true)) : error(409, "command_id_conflict");
    }
    return json(201, accepted(store(sub.command_id, sub.text, conversation), false));
  }

  function handle(url, init) {
    const method = init.method ?? "GET";
    if (method === "POST") return handlePost(url, init.body);
    if (url.pathname === "/v1/environment") {
      return json(200, { environment_id: state.environmentId, journal_generation: 1 });
    }
    if (url.pathname.startsWith("/v1/commands/")) {
      const command = state.commands.get(decodeURIComponent(url.pathname.slice(13)));
      return command ? json(200, accepted(command, true)) : error(404, "unknown_command");
    }
    const entries = [...state.commands.values()].map((c) => ({
      position: c.receipt.queue_position,
      command_id: c.receipt.command_id,
      model: c.receipt.snapshot.model,
      event_seq: c.receipt.event_seq,
    }));
    return json(200, {
      environment_id: state.environmentId,
      conversation_id: conversationId,
      journal_generation: 1,
      watermark: entries.length,
      entries,
    });
  }

  async function fetch(input, init = {}) {
    const url = new URL(String(input));
    state.requests.push({
      method: init.method ?? "GET",
      path: url.pathname,
      body: init.body ?? null,
      authorization: init.headers?.Authorization ?? null,
      credentials: init.credentials,
    });
    const fault = state.faults.shift() ?? "pass";
    if (fault === "drop_before") throw new TypeError("Failed to fetch");
    if (typeof fault === "object") return error(fault.status, fault.code ?? "fault");
    const response = handle(url, init); // the server has now acted ("committed")
    if (fault === "lose_reply") throw new TypeError("Failed to fetch");
    if (fault === "gateway_502") return error(502, "bad_gateway", "upstream reply lost");
    if (fault === "hang") {
      return new Promise((_resolve, reject) => {
        init.signal.addEventListener("abort", () =>
          reject(new DOMException("aborted", "AbortError")),
        );
      });
    }
    return response;
  }

  return {
    fetch,
    state,
    /** Queue a fault for the next request: a name or `{ status, code }`. */
    next: (fault) => state.faults.push(fault),
    /** Replace the backend at the same origin with an empty, different environment. */
    swapEnvironment(next) {
      state.environmentId = next;
      state.commands = new Map();
    },
    /** Another client stores its own intent under a chosen command ID. */
    plant: (commandId, text) => store(commandId, text),
    posts: () => state.requests.filter((r) => r.method === "POST"),
  };
}

export const TARGET = {
  apiOrigin: "http://127.0.0.1:7411",
  conversationId: "conv-1",
  key: "http://127.0.0.1:7411|conv-1",
};
export const OTHER_TARGET = {
  apiOrigin: "http://127.0.0.1:7410",
  conversationId: "conv-1",
  key: "http://127.0.0.1:7410|conv-1",
};
export const bindingFor = (target, environmentId = "env-a") => ({
  targetKey: target.key,
  conversationId: target.conversationId,
  environmentId,
});
export const TOKEN = "test-mac-token-0123456789abcdef0123456789";
