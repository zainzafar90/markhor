import assert from "node:assert/strict";
import { test } from "node:test";

import { describeServer, probeTargets } from "./server-status.ts";
import type { ProbeState } from "./server-probe.ts";

const ONLINE: ProbeState = { kind: "online", environmentId: "e", agents: ["claude"] };

test("a switched-off server reads as off even if an old reply says online", () => {
  assert.deepEqual(describeServer(ONLINE, true), { dot: "off", label: "Switched off" });
});

test("each reply has its own dot and words, so offline is not mistaken for a bad token", () => {
  assert.deepEqual(describeServer(ONLINE, false), { dot: "online", label: "Online" });
  assert.deepEqual(describeServer({ kind: "offline", reason: "timed out" }, false), {
    dot: "offline",
    label: "Offline · timed out",
  });
  assert.deepEqual(describeServer({ kind: "unauthorized" }, false), {
    dot: "unauthorized",
    label: "Needs pairing again",
  });
});

test("before the first reply a server reads as checking, not offline", () => {
  assert.deepEqual(describeServer({ kind: "checking" }, false), {
    dot: "checking",
    label: "Checking…",
  });
  assert.deepEqual(describeServer(undefined, false), { dot: "checking", label: "Checking…" });
});

test("only live sessions are probed, so a switched-off server with none is never asked", () => {
  const api = { getEnvironment: () => Promise.reject(new Error("must not be called")) };
  const sessions = [
    { environment: { key: "a", label: "a", current: true }, api },
    { environment: { key: "b", label: "b", current: false }, api },
  ];

  assert.deepEqual(
    probeTargets(sessions).map((target) => target.key),
    ["a", "b"],
  );
});
