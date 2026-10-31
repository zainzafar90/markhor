import assert from "node:assert/strict";
import { test } from "node:test";

import type { ScriptRun } from "../contract/workspace/project-script-contract.ts";
import { scriptRows } from "./script-rows.ts";

const run: ScriptRun = {
  run_id: "r",
  conversation_id: "c",
  name: "old",
  command: "pnpm dev",
  trigger: "manual",
  status: "running",
  exit_code: null,
  output: "",
  output_truncated: false,
  started_at: "2026-10-29T00:00:00Z",
  ended_at: null,
};

test("a removed running script still has a row to stop it", () => {
  assert.deepEqual(scriptRows([], [run]), [{ script: null, run }]);
});

test("a renamed script keeps the old run beside the new launch row", () => {
  const script = { name: "new", command: "pnpm dev", timeout_secs: 10 };
  const rows = scriptRows([script], [run]);

  assert.deepEqual(rows, [
    { script, run: undefined },
    { script: null, run },
  ]);
  assert.deepEqual(scriptRows([], [{ ...run, status: "stopped" }]), []);
});
