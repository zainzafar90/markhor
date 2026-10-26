import assert from "node:assert/strict";
import { describe, it } from "node:test";

import { accountsGates } from "./bench-gates-accounts.ts";
import type { AccountsResult } from "./scenario-accounts.ts";

function measured(overrides: Partial<AccountsResult> = {}): AccountsResult {
  return {
    accounts: 6,
    coldMs: [400, 500, 600],
    cachedMs: [2, 3, 4],
    cachedCalls: 0,
    idle: { seconds: 10, calls: 0 },
    callsPerRefresh: 11,
    ...overrides,
  };
}

const failing = (overrides: Partial<AccountsResult>): string[] =>
  accountsGates(measured(overrides))
    .filter((gate) => !gate.pass)
    .map((gate) => gate.name);

describe("accounts gates", () => {
  it("pass for a healthy run", () => {
    assert.deepEqual(failing({}), []);
  });

  it("fail a slow cached list", () => {
    assert.deepEqual(failing({ cachedMs: [60, 70, 80] }), [
      "Account list read, 6 accounts, probes cached",
    ]);
  });

  it("fail a slow refresh", () => {
    assert.deepEqual(failing({ coldMs: [4_000, 5_000, 6_000] }), [
      "Account list refresh, 6 accounts probed",
    ]);
  });

  it("fail a cached read that runs a CLI", () => {
    assert.deepEqual(failing({ cachedCalls: 3 }), ["CLI calls by cached account reads"]);
  });

  it("fail a CLI call while idle, since nothing may poll", () => {
    assert.deepEqual(failing({ idle: { seconds: 10, calls: 1 } }), ["CLI calls while idle"]);
  });
});
