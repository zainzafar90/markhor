import assert from "node:assert/strict";
import { test } from "node:test";

import { settle, voiceEnv, type VoiceEnv } from "./voice-mode-fixture.ts";

function sendWords(env: VoiceEnv): void {
  env.voice.start();
  env.speakAndPause("run the tests");
  env.clock.advance(2_000);
}

test("it does not start, and says why, when this device cannot do voice mode", () => {
  const env = voiceEnv();

  env.options.blocked = "No on-device voice here";
  env.voice.start();

  assert.equal(env.view(), "off");
  assert.equal(env.notice(), "No on-device voice here");
  assert.equal(env.mic.counts.starts, 0);
});

test("it does not start while dictation holds the microphone", () => {
  const env = voiceEnv();

  env.options.claimable = false;
  env.voice.start();

  assert.equal(env.view(), "off");
  assert.equal(env.mic.counts.starts, 0);
  assert.equal(env.held.screen, 0);
});

test("it does not listen while an approval or question waits", () => {
  const env = voiceEnv();

  env.run.awaiting = true;
  env.voice.start();

  assert.equal(env.view(), "paused");
  assert.equal(env.mic.counts.starts, 0);
  assert.deepEqual(env.said.at(-1)?.lines, ["The agent needs you; it's on screen"]);
});

test("an approval while the agent works closes the mic, speaks the warning and reads nothing", async () => {
  const env = voiceEnv();

  sendWords(env);
  env.run.active = "run-1";
  env.run.awaiting = true;
  env.run.change();
  await settle();

  assert.equal(env.view(), "paused");
  assert.deepEqual(env.said.at(-1)?.lines, ["The agent needs you; it's on screen"]);
  assert.equal(env.mic.counts.starts, 1);
  assert.deepEqual(env.sent, ["run the tests"]);
});

test("an approval in the edit window keeps the words and sends nothing", () => {
  const env = voiceEnv();

  env.voice.start();
  env.speakAndPause("yes do it");
  env.run.awaiting = true;
  env.run.change();
  env.clock.advance(5_000);

  assert.deepEqual(env.sent, []);
  assert.deepEqual(env.kept, ["yes do it"]);
  assert.equal(env.view(), "paused");
});

test("an approval that appears just as the window ends sends nothing", () => {
  const env = voiceEnv();

  env.voice.start();
  env.speakAndPause("approve it");
  env.clock.advance(1_999);
  env.run.awaiting = true;
  env.clock.advance(5);

  assert.deepEqual(env.sent, []);
  assert.deepEqual(env.kept, ["approve it"]);
});

test("listening again after the warning does not reopen the mic while the approval still waits", () => {
  const env = voiceEnv();

  env.run.awaiting = true;
  env.voice.start();
  env.voice.listenAgain();

  assert.equal(env.mic.counts.starts, 0);
  assert.equal(env.view(), "paused");
});

test("a denied microphone shows the reason and keeps the words heard", () => {
  const env = voiceEnv();

  env.voice.start();
  env.mic.open();
  env.mic.say("kept anyway");
  env.mic.emit({ kind: "failed", failure: { reason: "busy", message: "Microphone is busy" } });

  assert.deepEqual(env.kept, ["kept anyway"]);
  assert.equal(env.notice(), "Microphone is busy");
  assert.equal(env.view(), "paused");
});
