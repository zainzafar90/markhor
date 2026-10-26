import assert from "node:assert/strict";
import { test } from "node:test";

import { settle, voiceEnv, type VoiceEnv } from "./voice-mode-fixture.ts";

function sendWords(env: VoiceEnv): void {
  env.voice.start();
  env.speakAndPause("run the tests");
  env.clock.advance(2_000);
}

test("ending while the mic is still opening cancels it and a late open does nothing", () => {
  const env = voiceEnv();

  env.voice.start();
  env.voice.end("hidden");
  env.mic.open();
  env.mic.say("late words");
  env.clock.advance(5_000);

  assert.equal(env.view(), "off");
  assert.equal(env.mic.counts.cancels, 1);
  assert.deepEqual(env.held, { mic: 0, screen: 0 });
  assert.equal(env.clock.active(), 0);
});

test("hiding the page mid-sentence ends voice mode, cancels the mic and sends nothing", () => {
  const env = voiceEnv();

  env.voice.start();
  env.mic.open();
  env.mic.say("half a sent");
  env.voice.end("hidden");
  env.clock.advance(10_000);

  assert.deepEqual(env.sent, []);
  assert.equal(env.mic.counts.cancels, 1);
  assert.equal(env.notice(), "Voice mode stopped when the page was hidden");
});

test("ending in the edit window keeps the words in the composer", () => {
  const env = voiceEnv();

  env.voice.start();
  env.speakAndPause("do not lose me");
  env.voice.end("user");
  env.clock.advance(5_000);

  assert.deepEqual(env.kept, ["do not lose me"]);
  assert.deepEqual(env.sent, []);
});

test("ending while the reply is prepared drops it, so nothing is spoken afterwards", async () => {
  const env = voiceEnv();

  sendWords(env);
  env.run.active = "run-1";
  env.run.change();
  env.run.active = null;
  env.run.change();
  env.voice.end("user");
  await settle();

  assert.equal(env.said.length, 0);
  assert.equal(env.view(), "off");
});

test("ending while the reply is read cancels the speech and leaves nothing held", async () => {
  const env = voiceEnv();

  sendWords(env);
  env.run.active = "run-1";
  env.run.change();
  env.run.active = null;
  env.run.change();
  await settle();
  env.voice.end("user");

  assert.equal(env.said.at(-1)?.cancelled, true);
  assert.deepEqual(env.held, { mic: 0, screen: 0 });
});

test("run changes after the end do nothing", () => {
  const env = voiceEnv();

  sendWords(env);
  env.voice.end("user");
  env.run.awaiting = true;
  env.run.change();

  assert.equal(env.said.length, 0);
  assert.equal(env.view(), "off");
});

test("two minutes with no speech ends voice mode and closes the mic", () => {
  const env = voiceEnv();

  env.voice.start();
  env.mic.open();
  env.clock.advance(120_300);

  assert.equal(env.view(), "off");
  assert.equal(env.notice(), "Voice mode stopped after 2 minutes of silence");
  assert.equal(env.mic.counts.cancels, 1);
});

test("an engine that stops early keeps the words, sends nothing and never reopens by itself", () => {
  const env = voiceEnv();

  env.voice.start();
  env.mic.open();
  env.mic.say("half a thought");
  env.clock.advance(200);
  env.mic.emit({ kind: "final", text: "half a thought" });
  env.clock.advance(60_000);

  assert.deepEqual(env.kept, ["half a thought"]);
  assert.deepEqual(env.sent, []);
  assert.equal(env.view(), "paused");
  assert.equal(env.mic.counts.starts, 1);
});

test("talking past two minutes puts the words in the composer instead of sending", () => {
  const env = voiceEnv();

  env.voice.start();
  env.mic.open();

  for (let second = 0; second < 125; second += 1) {
    env.mic.say(`word ${second}`);
    env.clock.advance(1_000);
  }

  assert.deepEqual(env.sent, []);
  assert.equal(env.kept.length, 1);
  assert.equal(env.view(), "paused");
});

test("starting twice opens one session", () => {
  const env = voiceEnv();

  env.voice.start();
  env.voice.start();

  assert.equal(env.mic.counts.starts, 1);
  assert.deepEqual(env.held, { mic: 1, screen: 1 });
});
