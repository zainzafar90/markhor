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

test("a pause as long as the setting after words stops the mic and settles on the final words", () => {
  const env = setup();

  speak(env, "run the tests");
  env.clock.advance(1_300);

  assert.equal(env.mic.counts.stops, 1);

  env.mic.emit({ kind: "final", text: "run the tests please" });

  assert.equal(env.log.at(-1), "settled:run the tests please");
});

test("a long quiet before any words never settles", () => {
  const env = setup();

  env.mic.open();
  env.clock.advance(60_000);

  assert.equal(env.mic.counts.stops, 0);
  assert.ok(!env.log.some((line) => line.startsWith("settled")));
});

test("words that keep changing keep the end of speech away", () => {
  const env = setup();

  env.mic.open();
  env.mic.say("one");
  env.clock.advance(1_000);
  env.mic.say("one two");
  env.clock.advance(1_000);

  assert.equal(env.mic.counts.stops, 0);
});

test("a repeated identical partial does not push the end of speech back", () => {
  const env = setup();

  speak(env, "one");
  env.clock.advance(700);
  env.mic.say("one");
  env.clock.advance(600);

  assert.equal(env.mic.counts.stops, 1);
});

test("finishing by hand settles without waiting for the pause", () => {
  const env = setup();

  speak(env, "hello there");
  env.take.finish();
  env.mic.emit({ kind: "final", text: "hello there" });

  assert.equal(env.mic.counts.stops, 1);
  assert.equal(env.log.at(-1), "settled:hello there");
});

test("no final result in three seconds falls back to the last words and cancels the mic", () => {
  const env = setup();

  speak(env, "last words");
  env.take.finish();
  env.clock.advance(3_100);

  assert.equal(env.mic.counts.cancels, 1);
  assert.equal(env.log.at(-1), "settled:last words");
});

test("the engine ending on its own before the pause is early, so nothing is sent from it", () => {
  const env = setup();

  speak(env, "half a thought");
  env.clock.advance(300);
  env.mic.emit({ kind: "final", text: "half a thought" });

  assert.equal(env.log.at(-1), "early:half a thought");
});

test("the engine ending on its own after a full pause settles", () => {
  const env = setup();

  speak(env, "all done");
  env.clock.advance(1_220);
  env.mic.emit({ kind: "final", text: "all done" });

  assert.equal(env.log.at(-1), "settled:all done");
});

test("an engine ending silently on its own is reported early with no words", () => {
  const env = setup();

  env.mic.open();
  env.clock.advance(2_000);
  env.mic.emit({ kind: "final", text: "" });

  assert.equal(env.log.at(-1), "early:");
});
