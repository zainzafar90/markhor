import assert from "node:assert/strict";
import { test } from "node:test";

import type { Failure } from "../dictation/dictation-recognizer.ts";
import { fakeClock } from "../dictation/dictation-take-fixture.ts";
import { openTake, type TakeHooks } from "./voice-mode-take.ts";
import { fakeMic, type FakeMic } from "./voice-mode-take-fixture.ts";

type Log = string[];

function setup(mic: FakeMic = fakeMic(), silenceMs = 1_200) {
  const clock = fakeClock();
  const log: Log = [];
  const hooks: TakeHooks = {
    listening: () => log.push("listening"),
    finishing: () => log.push("finishing"),
    frame: (shown) => log.push(`frame:${shown.partial}`),
    settled: (text) => log.push(`settled:${text}`),
    early: (text) => log.push(`early:${text}`),
    timeout: (kind, text) => log.push(`${kind}:${text}`),
    failed: (failure: Failure, text) => log.push(`failed:${failure.reason}:${text}`),
  };
  const take = openTake({ ...clock, recognizer: mic.recognizer, language: null, silenceMs }, hooks);

  return { clock, log, mic, take };
}

function speak(env: ReturnType<typeof setup>, text: string): void {
  env.mic.open();
  env.mic.say(text);
}

test("two minutes with no words reports idle and cancels the mic", () => {
  const env = setup();

  env.mic.open();
  env.clock.advance(120_200);

  assert.equal(env.log.at(-1), "idle:");
  assert.equal(env.mic.counts.cancels, 1);
});

test("two minutes of talking reports the cap with the words and cancels the mic", () => {
  const env = setup();

  speak(env, "start");
  for (let second = 0; second < 125; second += 1) {
    env.mic.say(`start ${second}`);
    env.clock.advance(1_000);
  }

  assert.equal(env.log.at(-1)?.startsWith("cap:start"), true);
  assert.equal(env.mic.counts.cancels, 1);
});

test("cancel closes the mic and later events change nothing", () => {
  const env = setup();

  env.take.cancel();
  env.mic.open();
  env.mic.say("late");
  env.clock.advance(5_000);

  assert.equal(env.mic.counts.cancels, 1);
  assert.deepEqual(env.log, []);
  assert.equal(env.clock.active(), 0);
});

test("cancel while the mic is still opening leaves no timer and no later words", () => {
  const env = setup();

  env.take.cancel();
  env.mic.open();

  assert.equal(env.clock.active(), 0);
  assert.deepEqual(env.log, []);
});

test("a failure after words keeps the words heard", () => {
  const env = setup();

  speak(env, "keep me");
  env.mic.emit({ kind: "failed", failure: { reason: "busy", message: "busy" } });

  assert.equal(env.log.at(-1), "failed:busy:keep me");
});

test("a mic that throws on start is a failure, not a crash", () => {
  const env = setup(fakeMic({ failStart: new Error("no mic") }));

  assert.equal(env.log.at(-1), "failed:unavailable:");
});

test("the screen is redrawn only when the seconds, level or words change", () => {
  const env = setup();

  speak(env, "one");
  env.clock.advance(120);
  env.clock.advance(120);

  assert.deepEqual(
    env.log.filter((line) => line.startsWith("frame")),
    ["frame:", "frame:one"],
  );
});
