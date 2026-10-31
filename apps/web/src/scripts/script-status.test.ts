import assert from "node:assert/strict";
import { test } from "node:test";

import type { ScriptRun } from "../contract/workspace/project-script-contract.ts";
import { anyRunning, withRun } from "./script-queries.ts";
import { durationLabel, runLabel, runTone } from "./script-status.ts";

function run(patch: Partial<ScriptRun>): ScriptRun {
  return {
    run_id: "r",
    conversation_id: "c",
    name: "setup",
    command: "pnpm i",
    trigger: "setup",
    status: "running",
    exit_code: null,
    output: "",
    output_truncated: false,
    started_at: "2026-10-25T10:00:00.000Z",
    ended_at: null,
    ...patch,
  };
}

test("a failure names its exit code and time so it reads clearly", () => {
  const failed = run({ status: "failed", exit_code: 3, ended_at: "2026-10-25T10:00:04.250Z" });

  assert.equal(runLabel(failed), "setup failed, exit 3 · 4.3s");
  assert.equal(runTone(failed), "bad");
});

test("a run cut off by a restart is unknown, never failed or succeeded", () => {
  const unknown = run({ status: "unknown", ended_at: "2026-10-25T10:02:05.000Z" });

  assert.equal(runLabel(unknown), "setup outcome unknown, the server restarted · 2m 5s");
  assert.equal(runTone(unknown), "warn");
});

test("a live run has no duration and keeps polling", () => {
  assert.equal(runLabel(run({})), "setup running…");
  assert.equal(anyRunning([run({})]), true);
  assert.equal(anyRunning([run({ status: "succeeded" })]), false);
  assert.equal(durationLabel("bad", "2026-10-25T10:00:00.000Z"), null);
});

test("a newer run of a script replaces the older one only", () => {
  const runs = [run({ name: "setup" }), run({ name: "test", run_id: "old" })];
  const merged = withRun(runs, run({ name: "test", run_id: "new" }));

  assert.deepEqual(
    merged.map((each) => [each.name, each.run_id]),
    [
      ["setup", "r"],
      ["test", "new"],
    ],
  );
});
