import assert from "node:assert/strict";
import { test } from "node:test";

import { STOP_GRACE_MS } from "../dictation/dictation-take.ts";
import { piece, settle } from "./voice-mode-fixture.ts";
import { playbackRig } from "./voice-mode-playback-fixture.ts";
import { last, OWNER } from "./voice-reader-fixture.ts";

function noCancelResult(): never {
  throw new Error("microphone cancellation has not started");
}

test("read aloud closes the microphone before speech and keeps unsent words", async () => {
  const env = playbackRig();

  env.voice.start();
  env.mic.open();
  env.mic.say("my unfinished request");
  env.reader.start(OWNER, [piece("the reply")]);
  await settle();

  assert.deepEqual(env.cancelledWhenSpeechStarted, [1]);
  assert.deepEqual(env.kept, ["my unfinished request"]);
  env.mic.say("the reply");
  env.clock.advance(5_000);
  assert.deepEqual(env.sent, []);
  assert.equal(env.mic.counts.starts, 1);
  last(env.spoken).events.onEnd();
  await settle();
  assert.equal(env.mic.counts.starts, 2);
});

test("read aloud waits for asynchronous microphone closure before speaking", async () => {
  let finishCancel: (closed: boolean) => void = noCancelResult;
  const closed = new Promise<boolean>((resolve) => void (finishCancel = resolve));
  const env = playbackRig({ cancel: () => closed });

  env.voice.start();
  env.mic.open();
  env.reader.start(OWNER, [piece("the reply")]);

  assert.equal(env.spoken.length, 0);
  finishCancel(true);
  await settle();
  assert.equal(env.spoken.length, 1);
});

test("interrupt waits for microphone closure before listening again", async () => {
  let finishCancel: (closed: boolean) => void = noCancelResult;
  const closed = new Promise<boolean>((resolve) => void (finishCancel = resolve));
  const env = playbackRig({ cancel: () => closed });

  env.voice.start();
  env.mic.open();
  env.reader.start(OWNER, [piece("the reply")]);
  env.voice.interrupt();

  assert.equal(env.mic.counts.starts, 1);
  assert.equal(env.spoken.length, 0);
  finishCancel(true);
  await settle();
  assert.equal(env.mic.counts.starts, 2);
});

test("ending voice mode still waits for microphone closure before reading", async () => {
  let finishCancel: (closed: boolean) => void = noCancelResult;
  const closed = new Promise<boolean>((resolve) => void (finishCancel = resolve));
  const env = playbackRig({ cancel: () => closed });

  env.voice.start();
  env.mic.open();
  env.voice.end("user");
  env.reader.start(OWNER, [piece("the reply")]);
  assert.equal(env.spoken.length, 0);
  finishCancel(true);
  await settle();
  assert.equal(env.spoken.length, 1);
});

test("a failed microphone close prevents playback and reports the failure", async () => {
  const env = playbackRig({ cancel: () => Promise.resolve(false) });

  env.voice.start();
  env.mic.open();
  env.reader.start(OWNER, [piece("the reply")]);
  await settle();

  assert.equal(env.spoken.length, 0);
  assert.equal(env.voice.get().view.phase, "paused");
  assert.equal(env.voice.get().notice?.text, "Microphone could not close");
});

test("replacing voice playback does not reopen the microphone until the shared reader is idle", async () => {
  const env = playbackRig();

  env.voice.start();
  env.mic.open();
  env.mic.say("run the tests");
  env.clock.advance(1_300);
  env.mic.emit({ kind: "final", text: "run the tests" });
  env.clock.advance(2_000);
  env.setRun("run-1");
  env.setRun(null);
  await settle();
  env.reader.start(OWNER, [piece("replacement")]);

  assert.equal(env.mic.counts.starts, 1);
  env.mic.say("replacement");
  env.clock.advance(5_000);
  assert.deepEqual(env.sent, ["run the tests"]);
  last(env.spoken).events.onEnd();
  assert.equal(env.mic.counts.starts, 2);
});

test("starting voice mode during an existing reading waits for playback to finish", () => {
  const env = playbackRig();

  env.reader.start(OWNER, [piece("already speaking")]);
  env.voice.start();

  assert.equal(env.mic.counts.starts, 0);
  last(env.spoken).events.onEnd();
  assert.equal(env.mic.counts.starts, 1);
});

test("read aloud during confirmation leaves automatic send intact", () => {
  const env = playbackRig();

  env.voice.start();
  env.mic.open();
  env.mic.say("send after confirmation");
  env.clock.advance(1_300);
  env.mic.emit({ kind: "final", text: "send after confirmation" });
  env.reader.start(OWNER, [piece("reading")]);
  env.clock.advance(5_000);

  assert.deepEqual(env.sent, ["send after confirmation"]);
  assert.deepEqual(env.kept, []);
});

test("confirmation after a finalization timeout waits for microphone closure before reading", async () => {
  let finishCancel: (closed: boolean) => void = noCancelResult;
  const closed = new Promise<boolean>((resolve) => void (finishCancel = resolve));
  const env = playbackRig({ cancel: () => closed });

  env.voice.start();
  env.mic.open();
  env.mic.say("send this");
  env.voice.finishSpeaking();
  env.clock.advance(STOP_GRACE_MS);
  assert.equal(env.voice.get().view.phase, "confirming");
  env.reader.start(OWNER, [piece("reading")]);
  assert.equal(env.spoken.length, 0);
  finishCancel(true);
  await settle();
  assert.equal(env.spoken.length, 1);
});

test("an approval pause does not reopen the microphone when its announcement ends", async () => {
  const env = playbackRig();

  env.voice.start();
  env.mic.open();
  env.reader.start(OWNER, [piece("reading")]);
  env.setAwaiting(true);
  assert.equal(env.voice.get().view.phase, "paused");
  env.setAwaiting(false);
  await settle();
  last(env.spoken).events.onEnd();

  assert.equal(env.voice.get().view.phase, "paused");
  assert.equal(env.mic.counts.starts, 1);
});
