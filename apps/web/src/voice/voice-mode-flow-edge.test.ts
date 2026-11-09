import assert from "node:assert/strict";
import { test } from "node:test";

import { piece, settle, voiceEnv, type VoiceEnv } from "./voice-mode-fixture.ts";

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

test("a send behind a running turn says queued and waits for the turn after it", async () => {
  const env = voiceEnv();

  env.run.active = "busy";
  sendWords(env);

  assert.deepEqual(env.said.at(-1)?.lines, ["Queued"]);

  env.run.active = null;
  env.run.change();
  await settle();

  assert.equal(env.view(), "waiting");

  env.run.active = "mine";
  env.run.change();
  env.run.active = null;
  env.run.change();
  await settle();

  assert.equal(env.view(), "speaking");
});

test("a send while offline says it will go when the connection is back", () => {
  const env = voiceEnv();

  env.options.online = false;
  sendWords(env);

  assert.deepEqual(env.said.at(-1)?.lines, ["Not connected; it will send when back"]);
  assert.equal(env.view(), "waiting");
});

test("a failed send keeps the words in the composer and pauses", () => {
  const env = voiceEnv();

  env.options.sendResult = { kind: "failed", message: "Not sent: still connecting." };
  sendWords(env, "ship it");

  assert.deepEqual(env.kept, ["ship it"]);
  assert.equal(env.view(), "paused");
  assert.equal(env.notice(), "Not sent: still connecting.");
});

test("a reply that cannot be prepared says so and listens again", async () => {
  const env = voiceEnv();

  env.setReply(new Error("parse failed"));
  sendWords(env);
  finishRun(env);
  await settle();

  assert.equal(env.view(), "starting");
  assert.equal(env.notice(), "Could not read this reply; it is on screen");
});

test("a reply with nothing to read says so and listens again", async () => {
  const env = voiceEnv();

  env.setReply([]);
  sendWords(env);
  finishRun(env);
  await settle();

  assert.equal(env.view(), "starting");
  assert.equal(env.notice(), "Nothing to read in this reply; it is on screen");
});

test("a reading that fails shows why and listens again", async () => {
  const env = voiceEnv();

  env.setReply([piece("Hello.")]);
  sendWords(env);
  finishRun(env);
  await settle();
  env.said.at(-1)?.done({ kind: "failed", message: "The voice stopped" });

  assert.equal(env.view(), "starting");
  assert.equal(env.notice(), "The voice stopped");
});

test("a silent engine end while listening reopens the mic without another tone", () => {
  const env = voiceEnv();

  env.voice.start();
  env.mic.open();
  env.clock.advance(8_000);
  env.mic.emit({ kind: "failed", failure: { reason: "no-speech", message: "none" } });
  env.mic.open();

  assert.equal(env.mic.counts.starts, 2);
  assert.deepEqual(env.tones, ["listening"]);
  assert.equal(env.view(), "listening");
});

test("the listening tone plays before the microphone starts", () => {
  const env = voiceEnv();
  const start = env.mic.recognizer.start;
  const heardBeforeStart: string[][] = [];

  env.mic.recognizer.start = (options, onEvent) => {
    heardBeforeStart.push([...env.tones]);

    return start(options, onEvent);
  };
  env.voice.start();

  assert.deepEqual(heardBeforeStart, [["listening"]]);
});

test("the microphone starts only after the listening tone has finished", () => {
  const env = voiceEnv();

  env.options.toneMs = 120;
  env.voice.start();

  assert.deepEqual(env.tones, ["listening"]);
  assert.equal(env.mic.counts.starts, 0);
  assert.equal(env.view(), "starting");
  env.clock.advance(119);
  assert.equal(env.mic.counts.starts, 0);
  env.clock.advance(1);
  assert.equal(env.mic.counts.starts, 1);
});

test("ending during the tone never opens the microphone", () => {
  const env = voiceEnv();

  env.options.toneMs = 120;
  env.voice.start();
  env.voice.end("user");
  env.clock.advance(500);

  assert.equal(env.mic.counts.starts, 0);
});
