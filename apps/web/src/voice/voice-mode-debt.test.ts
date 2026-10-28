import assert from "node:assert/strict";
import { test } from "node:test";

import { settle, voiceEnv } from "./voice-mode-fixture.ts";

test("voice mode reads a typed or other-device turn while listening", async () => {
  const env = voiceEnv();

  env.voice.start();
  env.mic.open();
  env.run.active = "typed-run";
  env.run.change();
  env.run.active = null;
  env.run.change();
  await settle();

  assert.deepEqual(env.said.at(-1)?.lines, ["All done."]);
  assert.equal(env.mic.counts.cancels, 1);
});

test("an approval pause retains the run until its reply finishes", async () => {
  const env = voiceEnv();

  env.voice.start();
  env.speakAndPause("run the tests");
  env.clock.advance(2_000);
  env.run.active = "approved-run";
  env.run.awaiting = true;
  env.run.change();
  env.run.awaiting = false;
  env.run.change();
  env.run.active = null;
  env.run.change();
  await settle();

  assert.deepEqual(env.said.at(-1)?.lines, ["All done."]);
});

test("voice playback stops at ninety seconds even for a slow short utterance", async () => {
  const env = voiceEnv();

  env.voice.start();
  env.speakAndPause("run the tests");
  env.clock.advance(2_000);
  env.run.active = "slow-run";
  env.run.change();
  env.run.active = null;
  env.run.change();
  await settle();

  const reading = env.said.at(-1);

  env.clock.advance(90_000);

  assert.equal(reading?.cancelled, true);
  assert.deepEqual(env.said.at(-1)?.lines, ["The rest of this reply is on screen."]);
});

test("empty Done taps cannot extend two minutes of silence", async () => {
  const env = voiceEnv();

  env.voice.start();
  env.mic.open();
  env.clock.advance(60_000);
  env.voice.finishSpeaking();
  env.mic.emit({ kind: "final", text: "" });
  await settle();
  env.mic.open();
  env.clock.advance(60_300);

  assert.equal(env.view(), "off");
  assert.equal(env.notice(), "Voice mode stopped after 2 minutes of silence");
});

test("a completed utterance cancels its playback deadline", async () => {
  const env = voiceEnv();

  env.voice.start();
  env.speakAndPause("run the tests");
  env.clock.advance(2_000);
  env.run.active = "short-run";
  env.run.change();
  env.run.active = null;
  env.run.change();
  await settle();
  env.said.at(-1)?.done({ kind: "ended" });
  await settle();
  env.clock.advance(90_000);

  assert.equal(env.said.length, 1);
  assert.equal(env.view(), "starting");
});
