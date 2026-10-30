import assert from "node:assert/strict";
import { test } from "node:test";

import { parseSpeechEvent, shellSynthesizer, type ShellSpeech } from "./voice-synth-shell.ts";

type Fake = {
  shell: ShellSpeech;
  calls: string[];
  send(event: unknown): void;
  listeners(): number;
  rejectNext(error: unknown): void;
};

function fakeShell(): Fake {
  const listeners = new Set<(event: unknown) => void>();
  const calls: string[] = [];
  let rejection: unknown = null;

  function answer(name: string): Promise<void> {
    calls.push(name);

    if (rejection !== null) {
      const error = rejection;

      rejection = null;

      return Promise.reject(error);
    }

    return Promise.resolve();
  }

  return {
    calls,
    send: (event) => [...listeners].forEach((listener) => listener(event)),
    listeners: () => listeners.size,
    rejectNext: (error) => (rejection = error),
    shell: {
      speak: (text, rate) => answer(`speak ${text} ${rate}`),
      pause: () => answer("pause"),
      resume: () => answer("resume"),
      stop: () => answer("stop"),
      subscribe(listener) {
        listeners.add(listener);

        return () => listeners.delete(listener);
      },
    },
  };
}

const flush = (): Promise<void> => new Promise((resolve) => setImmediate(resolve));

test("the app's ended message becomes an end", () => {
  assert.deepEqual(parseSpeechEvent({ kind: "ended" }), { kind: "ended" });
});

test("the app's failure message keeps its text", () => {
  assert.deepEqual(parseSpeechEvent({ kind: "failed", message: "no voice" }), {
    kind: "failed",
    message: "no voice",
  });
});

test("a message the page cannot read becomes a failure, not a silent end", () => {
  assert.equal(parseSpeechEvent({ kind: "weird" }).kind, "failed");
  assert.equal(parseSpeechEvent(null).kind, "failed");
  assert.equal(parseSpeechEvent({ kind: "failed" }).kind, "failed");
});

test("speaking passes the text and speed to the app and is ready on a desktop", () => {
  const fake = fakeShell();
  const speech = shellSynthesizer(fake.shell);

  assert.deepEqual(speech.availability(), { kind: "ready" });
  speech.speak("hello there", 1.5, { onEnd() {}, onError() {} });
  assert.deepEqual(fake.calls, ["speak hello there 1.5"]);
});

test("the app reporting the voice finished ends the piece once and drops the listener", () => {
  const fake = fakeShell();
  let ended = 0;

  shellSynthesizer(fake.shell).speak("x", 1, { onEnd: () => (ended += 1), onError() {} });
  fake.send({ kind: "ended" });
  fake.send({ kind: "ended" });
  assert.equal(ended, 1);
  assert.equal(fake.listeners(), 0);
});

test("a failure from the app is reported once with its message", () => {
  const fake = fakeShell();
  const errors: string[] = [];

  shellSynthesizer(fake.shell).speak("x", 1, {
    onEnd() {},
    onError: (failure) => errors.push(failure.message),
  });
  fake.send({ kind: "failed", message: "say is missing" });
  assert.deepEqual(errors, ["say is missing"]);
});

test("a rejected start reports the app's reason", async () => {
  const fake = fakeShell();
  const errors: string[] = [];

  fake.rejectNext({ reason: "unavailable", message: "Speech is only for Markhor's own page" });
  shellSynthesizer(fake.shell).speak("x", 1, {
    onEnd() {},
    onError: (failure) => errors.push(failure.message),
  });
  await flush();
  assert.deepEqual(errors, ["Speech is only for Markhor's own page"]);
  assert.equal(fake.listeners(), 0);
});

test("a rejection with no readable message still says speech failed", async () => {
  const fake = fakeShell();
  const errors: string[] = [];

  fake.rejectNext(42);
  shellSynthesizer(fake.shell).speak("x", 1, {
    onEnd() {},
    onError: (failure) => errors.push(failure.message),
  });
  await flush();
  assert.deepEqual(errors, ["The app could not speak"]);
});

test("cancel stops the app's voice and then hears nothing more from it", () => {
  const fake = fakeShell();
  let ended = 0;
  const handle = shellSynthesizer(fake.shell).speak("x", 1, {
    onEnd: () => (ended += 1),
    onError() {},
  });

  handle.cancel();
  fake.send({ kind: "ended" });
  assert.deepEqual(fake.calls.slice(1), ["stop"]);
  assert.equal(ended, 0);
  assert.equal(fake.listeners(), 0);
});

test("a failed pause is reported, since the voice would otherwise keep talking", async () => {
  const fake = fakeShell();
  const errors: string[] = [];
  const handle = shellSynthesizer(fake.shell).speak("x", 1, {
    onEnd() {},
    onError: (failure) => errors.push(failure.message),
  });

  await flush();
  fake.rejectNext({ reason: "unavailable", message: "Nothing is being read" });
  handle.pause();
  await flush();
  assert.deepEqual(errors, ["Nothing is being read"]);
});

test("pause and resume go to the app", () => {
  const fake = fakeShell();
  const handle = shellSynthesizer(fake.shell).speak("x", 1, { onEnd() {}, onError() {} });

  handle.pause();
  handle.resume();
  assert.deepEqual(fake.calls.slice(1), ["pause", "resume"]);
});
