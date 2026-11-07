import assert from "node:assert/strict";
import { test } from "node:test";

import { connectorRows } from "./connector-rows-model.ts";

const needsAuth = [{ name: "linear", state: "needs_auth" as const }];

test("each reported server is a row with its state in words", () => {
  const rows = connectorRows(
    [
      { name: "github", state: "connected" },
      { name: "linear", state: "needs_auth" },
      { name: "sentry", state: "failed" },
      { name: "slow", state: "pending" },
      { name: "off", state: "disabled" },
      { name: "odd", state: "unknown" },
    ],
    "claude",
  );

  assert.deepEqual(
    rows.map((row) => [row.name, row.stateText]),
    [
      ["github", "Connected"],
      ["linear", "Needs sign-in"],
      ["sentry", "Failed"],
      ["slow", "Connecting"],
      ["off", "Disabled"],
      ["odd", "Unknown"],
    ],
  );
});

test("the sign-in hint names the command that exists for that agent", () => {
  assert.equal(connectorRows(needsAuth, "claude")[0]?.hint, "Run /mcp in Claude Code to sign in");
  assert.equal(
    connectorRows(needsAuth, "codex")[0]?.hint,
    "Run codex mcp login linear in a terminal",
  );
  assert.equal(
    connectorRows(needsAuth, "opencode")[0]?.hint,
    "Sign in from the agent's own terminal",
  );
  assert.equal(connectorRows([{ name: "github", state: "connected" }], "claude")[0]?.hint, null);
});

test("nothing reported, or only our own server, shows no section", () => {
  assert.deepEqual(connectorRows([], "claude"), []);
  assert.deepEqual(connectorRows([{ name: "markhor", state: "connected" }], "claude"), []);
});
