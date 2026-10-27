import assert from "node:assert/strict";
import { test } from "node:test";

import { parseShellEvent, shellRecognizer, type ShellDictation } from "./dictation-shell.ts";
import type { RecognizerEvent } from "./dictation-recognizer.ts";

test("the shell's message kinds map to recognizer events", () => {
  assert.deepEqual(parseShellEvent({ kind: "listening" }), { kind: "listening" });
  assert.deepEqual(parseShellEvent({ kind: "level", level: 0.4 }), { kind: "level", level: 0.4 });
  assert.deepEqual(parseShellEvent({ kind: "partial", text: "hi" }), {
    kind: "partial",
    text: "hi",
  });
  assert.deepEqual(parseShellEvent({ kind: "final", text: "hi there" }), {
    kind: "final",
    text: "hi there",
  });
  assert.deepEqual(parseShellEvent({ kind: "failed", reason: "denied", message: "no mic" }), {
    kind: "failed",
    failure: { reason: "denied", message: "no mic" },
  });
});

test("an unreadable shell message is a visible failure, not silence", () => {
  for (const bad of [
    null,
    "text",
    { kind: "partial" },
    { kind: "level", level: "loud" },
    { kind: "wat" },
  ]) {
    const event = parseShellEvent(bad);

    assert.equal(event.kind, "failed", JSON.stringify(bad));
  }
});

const TAKE = 7;
const tick = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));

function fakeShell(): ShellDictation & { calls: string[]; send(event: unknown): void } {
  let listener: ((event: unknown) => void) | null = null;
  const calls: string[] = [];

  return {
    calls,
    send: (event) => listener?.({ take: TAKE, ...(event as object) }),
    start: (language) => {
      calls.push(`start:${language}`);
      return Promise.resolve(TAKE);
    },
    stop: () => {
      calls.push("stop");
      return Promise.resolve();
    },
    cancel: () => {
      calls.push("cancel");
      return Promise.resolve();
    },
    languages: () => Promise.resolve(["en-US"]),
    openSettings: () => Promise.resolve(),
    subscribe: (next) => {
      listener = next;
      return () => {
        listener = null;
        calls.push("unsubscribe");
      };
    },
  };
}

test("a take streams shell events and lets go of the listener on the final result", async () => {
  const shell = fakeShell();
  const seen: RecognizerEvent[] = [];
  const take = shellRecognizer(shell).start({ language: "en-GB" }, (event) => seen.push(event));

  await tick();
  shell.send({ kind: "listening" });
  shell.send({ kind: "partial", text: "one" });
  shell.send({ kind: "final", text: "one two" });
  take.stop();

  assert.deepEqual(
    seen.map((event) => event.kind),
    ["listening", "partial", "final"],
  );
  assert.ok(shell.calls.includes("start:en-GB"));
  assert.ok(shell.calls.includes("unsubscribe"));
});

test("a start the shell rejects is reported with its reason", async () => {
  const shell = fakeShell();
  const seen: RecognizerEvent[] = [];

  shell.start = () => Promise.reject({ reason: "busy", message: "Microphone is busy" });
  shellRecognizer(shell).start({ language: null }, (event) => seen.push(event));
  await new Promise((resolve) => setTimeout(resolve, 0));

  assert.deepEqual(seen, [
    { kind: "failed", failure: { reason: "busy", message: "Microphone is busy" } },
  ]);
});

test("cancel tells the shell and stops listening to it", async () => {
  const shell = fakeShell();
  const take = shellRecognizer(shell).start({ language: null }, () => {});

  const closing = take.cancel();
  assert.ok(shell.calls.includes("unsubscribe"));
  await closing;
  assert.ok(shell.calls.includes("cancel"));
});

test("a message from another take is dropped, early or late", async () => {
  const shell = fakeShell();
  const seen: RecognizerEvent[] = [];
  const raw = (event: object): void => shell.send({ ...event, take: 3 });

  shellRecognizer(shell).start({ language: null }, (event) => seen.push(event));
  raw({ kind: "final", text: "stale, before the start answered" });
  await tick();
  shell.send({ kind: "listening" });
  raw({ kind: "final", text: "stale, after" });
  shell.send({ kind: "partial", text: "mine" });

  assert.deepEqual(
    seen.map((event) => event.kind),
    ["listening", "partial"],
  );
});

test("messages that came before the start answered are replayed for this take", async () => {
  const shell = fakeShell();
  const seen: RecognizerEvent[] = [];

  shellRecognizer(shell).start({ language: null }, (event) => seen.push(event));
  shell.send({ kind: "listening" });
  assert.equal(seen.length, 0);
  await tick();
  assert.deepEqual(
    seen.map((event) => event.kind),
    ["listening"],
  );
});

test("a start that names no take is a visible failure", async () => {
  const shell = fakeShell();
  const seen: RecognizerEvent[] = [];

  shell.start = () => Promise.resolve(undefined as never);
  shellRecognizer(shell).start({ language: null }, (event) => seen.push(event));
  await tick();

  assert.deepEqual(
    seen.map((event) => event.kind),
    ["failed"],
  );
});
