import assert from "node:assert/strict";
import { test } from "node:test";

import type { SpeakOutcome } from "./voice-mode-types.ts";
import { speakerOn } from "./voice-mode-speaker.ts";
import { OWNER, last, pieces, setup } from "./voice-reader-fixture.ts";

function run(lines = pieces) {
  const env = setup();
  const outcomes: SpeakOutcome[] = [];
  const cancel = speakerOn(env.reader)("c1", lines, (outcome) => outcomes.push(outcome));

  return { ...env, outcomes, cancel };
}

test("the lines are spoken in order and the end is reported once after the last", () => {
  const env = run();

  last(env.spoken).events.onEnd();
  last(env.spoken).events.onEnd();
  last(env.spoken).events.onEnd();

  assert.deepEqual(
    env.spoken.map((each) => each.text),
    ["one", "two", "three"],
  );
  assert.deepEqual(env.outcomes, [{ kind: "ended" }]);
  assert.equal(env.reader.state().kind, "idle");
});

test("cancel stops the voice and nothing is reported afterwards", () => {
  const env = run();

  env.cancel();
  last(env.spoken).events.onEnd();

  assert.equal(last(env.spoken).cancelled, true);
  assert.deepEqual(env.outcomes, []);
  assert.equal(env.reader.state().kind, "idle");
});

test("a voice that fails is reported with its message and the failure is cleared", () => {
  const env = run();

  last(env.spoken).events.onError({ message: "The voice stopped" });

  assert.deepEqual(env.outcomes, [{ kind: "failed", message: "The voice stopped" }]);
  assert.equal(env.reader.state().kind, "idle");
});

test("another reading taking the voice ends ours without cutting the new one", () => {
  const env = run();

  env.reader.start({ ...OWNER, runId: "other" }, pieces);

  assert.deepEqual(env.outcomes, [{ kind: "ended" }]);
  assert.equal(env.reader.state().kind, "reading");

  env.cancel();

  assert.equal(env.reader.state().kind, "reading");
});

test("no lines is reported as failed, not as a silent success", () => {
  const env = run([]);

  assert.equal(env.outcomes[0]?.kind, "failed");
});

test("each speech is its own owner so it never shows as a reply being read", () => {
  const env = run();
  const state = env.reader.state();

  assert.equal(state.kind === "reading" && state.owner.runId.startsWith("voice-mode"), true);
});
