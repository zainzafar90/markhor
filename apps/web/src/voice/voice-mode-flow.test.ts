import assert from "node:assert/strict";
import { test } from "node:test";

import { settle, voiceEnv, type VoiceEnv } from "./voice-mode-fixture.ts";

/* start, speak, wait out the edit window: the message is sent */
function sendWords(env: VoiceEnv, text = "run the tests"): void {
  env.voice.start();
  env.speakAndPause(text);
  env.clock.advance(2_000);
}

function finishRun(env: VoiceEnv, id = "run-1"): void {
  env.run.active = id;
  env.run.change();
  env.run.active = null;
  env.run.change();
}

test("starting opens the mic, holds the screen awake and claims the microphone", () => {
  const env = voiceEnv();

  env.voice.start();
  env.mic.open();

  assert.equal(env.view(), "listening");
  assert.deepEqual(env.held, { mic: 1, screen: 1 });
  assert.deepEqual(env.tones, ["listening"]);
});

test("a pause after words shows them for two seconds before anything is sent", () => {
  const env = voiceEnv();

  env.voice.start();
  env.speakAndPause("run the tests");
  env.clock.advance(1_900);

  assert.equal(env.view(), "confirming");
  assert.deepEqual(env.sent, []);

  env.clock.advance(200);

  assert.deepEqual(env.sent, ["run the tests"]);
});

test("the spoken words are sent as one ordinary message and the tone says sent", () => {
  const env = voiceEnv();

  sendWords(env);

  assert.deepEqual(env.sent, ["run the tests"]);
  assert.equal(env.view(), "waiting");
  assert.deepEqual(env.tones, ["listening", "sent"]);
});

test("tapping the words in the edit window puts them in the composer and sends nothing", () => {
  const env = voiceEnv();

  env.voice.start();
  env.speakAndPause("fix the typo");
  env.voice.edit();
  env.clock.advance(5_000);

  assert.deepEqual(env.kept, ["fix the typo"]);
  assert.deepEqual(env.sent, []);
  assert.equal(env.view(), "paused");
});

test("finishing with nothing heard sends nothing and listens again", () => {
  const env = voiceEnv();

  env.voice.start();
  env.mic.open();
  env.voice.finishSpeaking();
  env.mic.emit({ kind: "final", text: "  " });
  env.clock.advance(5_000);

  assert.deepEqual(env.sent, []);
  assert.equal(env.notice(), "No speech heard");
  assert.equal(env.mic.counts.starts, 2);
});

test("the mic stays closed while the agent works and while its reply is read", async () => {
  const env = voiceEnv();

  sendWords(env);
  finishRun(env);
  await settle();

  assert.equal(env.view(), "speaking");
  assert.equal(env.mic.counts.starts, 1);
  assert.equal(env.mic.counts.cancels, 0);
  assert.deepEqual(env.said.at(-1)?.lines, ["All done."]);
});

test("the reply ready tone plays when the run that followed the send ends", async () => {
  const env = voiceEnv();

  sendWords(env);
  env.run.active = "run-1";
  env.run.change();

  assert.deepEqual(env.tones, ["listening", "sent"]);

  env.run.active = null;
  env.run.change();
  await settle();

  assert.deepEqual(env.tones, ["listening", "sent", "reply"]);
});

test("after the reply is read it listens again", async () => {
  const env = voiceEnv();

  sendWords(env);
  finishRun(env);
  await settle();
  env.said.at(-1)?.done({ kind: "ended" });

  assert.equal(env.view(), "starting");
  assert.equal(env.mic.counts.starts, 2);
});
