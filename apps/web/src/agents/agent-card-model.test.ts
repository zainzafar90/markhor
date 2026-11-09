import assert from "node:assert/strict";
import { test } from "node:test";

import type { AgentCliView, AgentUpdateView } from "../contract/agent/agent-cli-contract.ts";
import {
  accountLine,
  canUpdate,
  installPlan,
  loginPlan,
  signInPlan,
  updateLine,
  updatesHere,
  versionLine,
} from "./agent-card-model.ts";

function view(patch: Partial<AgentCliView> = {}): AgentCliView {
  return {
    harness: "claude",
    status: "signed_out",
    enabled: true,
    binary_path: "/bin/claude",
    off_path_at: null,
    version: "2.1.310",
    minimum_version: "2.1.0",
    sign_in: "signed_out",
    account: null,
    providers: [],
    fix: null,
    update_command: "claude update",
    login_command: "claude auth login",
    install_command: null,
    checked_at: "2026-10-26T09:00:00.000Z",
    update: null,
    latest_version: null,
    update_available: null,
    ...patch,
  };
}

function update(patch: Partial<AgentUpdateView>): AgentUpdateView {
  return {
    outcome: "running",
    from_version: "1.0.0",
    to_version: null,
    exit_code: null,
    last_line: null,
    output: "",
    started_at: "t0",
    ended_at: null,
    ...patch,
  };
}

test("a signed-out CLI with terminal access and an open chat signs in through that chat's terminal", () => {
  assert.deepEqual(signInPlan(view(), "allowed", "chat-1"), {
    kind: "terminal",
    chatId: "chat-1",
    command: "claude auth login",
  });
});

test("a device with its terminal off is told to run the login on the host", () => {
  const plan = signInPlan(view(), "device_off", "chat-1");

  assert.equal(plan.kind, "host");
  assert.match(plan.kind === "host" ? plan.why : "", /off for this device/);
});

test("through the hub, where no terminal answers, the host line is shown", () => {
  const plan = signInPlan(view(), "unavailable", "chat-1");

  assert.equal(plan.kind, "host");
  assert.match(plan.kind === "host" ? plan.why : "", /No terminal is reachable/);
});

test("a missing CLI offers its install line for a terminal prompt, only when it is missing", () => {
  const missing = view({
    binary_path: null,
    status: "not_installed",
    install_command: "npm install -g @openai/codex",
  });

  assert.deepEqual(installPlan(missing, "allowed", "chat-1"), {
    kind: "terminal",
    chatId: "chat-1",
    command: "npm install -g @openai/codex",
  });
  assert.equal(installPlan(view(), "allowed", "chat-1").kind, "none");
});

test("with no chat open on that server the host line is shown instead of a guess", () => {
  assert.equal(signInPlan(view(), "allowed", null).kind, "host");
});

test("sign-in is not offered to a missing, too old or signed-in CLI", () => {
  const missing = view({ binary_path: null, status: "not_installed" });
  const old = view({ status: "too_old" });
  const ready = view({ status: "ready", sign_in: "signed_in" });

  for (const each of [missing, old, ready]) {
    assert.equal(signInPlan(each, "allowed", "chat-1").kind, "none");
  }
});

test("while terminal access is still unknown the plan waits instead of guessing", () => {
  assert.equal(signInPlan(view(), null, "chat-1").kind, "checking");
});

test("update is offered for an installed CLI and not while one runs", () => {
  assert.equal(canUpdate(view(), null), true);
  assert.equal(canUpdate(view(), update({})), false);
  assert.equal(canUpdate(view({ binary_path: null }), null), false);
});

test("each update outcome reads in plain words", () => {
  assert.equal(
    updateLine(update({ outcome: "updated", to_version: "2.0.0" })),
    "Updated 1.0.0 → 2.0.0",
  );
  assert.equal(
    updateLine(update({ outcome: "already_latest", to_version: "1.0.0" })),
    "Already the latest (1.0.0)",
  );
  assert.equal(
    updateLine(update({ outcome: "failed", exit_code: 1, last_line: "EACCES" })),
    "Update failed (exit 1): EACCES",
  );
  assert.match(updateLine(update({ outcome: "unknown", last_line: null })), /Refresh/);
});

test("the version line says what is needed for a too-old CLI", () => {
  assert.equal(
    versionLine(view({ status: "too_old", version: "0.1.0", minimum_version: "0.146.0" })),
    "0.1.0 · needs 0.146.0 or newer",
  );
  assert.equal(versionLine(view({ version: null, binary_path: null })), "No binary found");
});

test("the account line shows the label, else each signed-in provider, never a signed-out CLI", () => {
  assert.equal(
    accountLine(view({ sign_in: "signed_in", account: "z@example.com" })),
    "Signed in as z@example.com",
  );
  assert.equal(
    accountLine(
      view({
        sign_in: "signed_in",
        providers: [
          { provider: "Anthropic", state: "signed_in" },
          { provider: "OpenAI", state: "signed_out" },
        ],
      }),
    ),
    "Signed in: Anthropic",
  );
  assert.equal(accountLine(view()), null);
});

test("an agent update starts only on a machine reached directly, never through the hub", () => {
  assert.equal(
    updatesHere({ key: "a", label: "a", current: true, machine: { kind: "local" } }),
    true,
  );
  assert.equal(updatesHere({ key: "b", label: "b", current: false }), true);
  assert.equal(
    updatesHere({
      key: "c",
      label: "c",
      current: false,
      machine: { kind: "peer", peer_id: "vps" },
    }),
    false,
  );
});

test("a signed-out CLI signs in through a chat-free terminal with no chat open", () => {
  assert.deepEqual(loginPlan(view(), "allowed"), {
    kind: "login",
    command: "claude auth login",
  });
  assert.equal(loginPlan(view(), "device_off").kind, "host");
  assert.equal(loginPlan(view(), null).kind, "checking");
  assert.equal(loginPlan(view({ sign_in: "signed_in" }), "allowed").kind, "none");
});
