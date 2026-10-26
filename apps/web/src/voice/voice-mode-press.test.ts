import assert from "node:assert/strict";
import { test } from "node:test";

import { settle, voiceEnv, type VoiceEnv } from "./voice-mode-fixture.ts";

function sendWords(env: VoiceEnv): void {
  env.voice.start();
  env.speakAndPause("run the tests");
  env.clock.advance(2_000);
}

function finishRun(env: VoiceEnv): void {
  env.run.active = "run-1";
  env.run.change();
  env.run.active = null;
  env.run.change();
}

async function untilSpeaking(env: VoiceEnv): Promise<void> {
  sendWords(env);
  finishRun(env);
  await settle();
}

test("a tap during the reply stops the speech and listens at once", async () => {
  const env = voiceEnv();

  await untilSpeaking(env);
  env.voice.interrupt();

  assert.equal(env.said.at(-1)?.cancelled, true);
  assert.equal(env.view(), "starting");
  assert.equal(env.mic.counts.starts, 2);
});

test("a tap while the reply is still being prepared listens and drops that reply", async () => {
  const env = voiceEnv();

  sendWords(env);
  finishRun(env);
  env.voice.interrupt();
  await settle();

  assert.equal(env.said.length, 0);
  assert.equal(env.mic.counts.starts, 2);
});

test("a tap with nothing being read changes nothing", () => {
  const env = voiceEnv();

  sendWords(env);
  env.voice.interrupt();

  assert.equal(env.view(), "waiting");
  assert.equal(env.mic.counts.starts, 1);
});

test("the shortcut starts voice mode when it is off", () => {
  const env = voiceEnv();

  env.voice.press();

  assert.equal(env.view(), "starting");
});

test("the shortcut while listening ends the speech and shows the words", () => {
  const env = voiceEnv();

  env.voice.press();
  env.mic.open();
  env.mic.say("quick one");
  env.voice.press();
  env.mic.emit({ kind: "final", text: "quick one" });

  assert.equal(env.view(), "confirming");
  assert.deepEqual(env.sent, []);
});

test("the shortcut in the edit window edits instead of sending", () => {
  const env = voiceEnv();

  env.voice.press();
  env.speakAndPause("careful");
  env.voice.press();
  env.clock.advance(5_000);

  assert.deepEqual(env.sent, []);
  assert.deepEqual(env.kept, ["careful"]);
});

test("the shortcut during the reply interrupts it", async () => {
  const env = voiceEnv();

  await untilSpeaking(env);
  env.voice.press();

  assert.equal(env.mic.counts.starts, 2);
});

test("the shortcut while the agent works ends voice mode", () => {
  const env = voiceEnv();

  sendWords(env);
  env.voice.press();

  assert.equal(env.view(), "off");
  assert.deepEqual(env.held, { mic: 0, screen: 0 });
});

test("the shortcut while paused listens again", () => {
  const env = voiceEnv();

  env.voice.start();
  env.speakAndPause("hold on");
  env.voice.edit();
  env.voice.press();

  assert.equal(env.mic.counts.starts, 2);
});

test("pressing the shortcut around a take never sends on its own", () => {
  const env = voiceEnv();

  env.voice.press();
  env.mic.open();
  env.voice.press();
  env.voice.press();

  assert.deepEqual(env.sent, []);
});
