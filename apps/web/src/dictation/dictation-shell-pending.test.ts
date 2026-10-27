import assert from "node:assert/strict";
import { test } from "node:test";

import { shellRecognizer, type ShellDictation } from "./dictation-shell.ts";

function delayedShell() {
  let complete: (() => void) | null = null;
  let active = false;
  let starts = 0;
  let cancels = 0;
  const listeners = new Set<(event: unknown) => void>();
  const shell: ShellDictation = {
    start() {
      starts += 1;

      if (starts > 1) {
        active = true;
        return Promise.resolve(1);
      }

      return new Promise((resolve) => {
        complete = () => {
          active = true;
          resolve(1);
        };
      });
    },
    stop: () => Promise.resolve(),
    cancel() {
      cancels += 1;
      active = false;
      return Promise.resolve();
    },
    languages: () => Promise.resolve([]),
    openSettings: () => Promise.resolve(),
    subscribe(listener) {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
  };

  return {
    shell,
    complete() {
      if (complete === null) {
        throw new Error("the start has not been called");
      }

      complete();
    },
    starts: () => starts,
    cancels: () => cancels,
    active: () => active,
    emit: (event: unknown) => listeners.forEach((listener) => listener(event)),
  };
}

test("a cancelled start is closed even when the shell registers it later", async () => {
  const env = delayedShell();
  const take = shellRecognizer(env.shell).start({ language: null }, () => {});
  const closing = take.cancel();

  env.complete();
  await closing;
  assert.equal(env.active(), false);
  assert.equal(env.cancels(), 1);
});

test("a later shell take waits until the cancelled start is fully closed", async () => {
  const env = delayedShell();
  const first = shellRecognizer(env.shell).start({ language: null }, () => {});
  const closing = first.cancel();

  shellRecognizer(env.shell).start({ language: null }, () => {});
  assert.equal(env.starts(), 1);
  env.complete();
  await closing;
  await Promise.resolve();
  assert.equal(env.starts(), 2);
  assert.equal(env.active(), true);
});

test("a queued take cannot receive events from the take being closed", async () => {
  const env = delayedShell();
  const first = shellRecognizer(env.shell).start({ language: null }, () => {});
  const closing = first.cancel();
  const seen: string[] = [];

  shellRecognizer(env.shell).start({ language: null }, (event) => seen.push(event.kind));
  env.emit({ kind: "listening" });
  env.complete();
  await closing;

  assert.deepEqual(seen, []);
});

test("repeated cancellation of a queued take waits for the previous close", async () => {
  const env = delayedShell();
  const first = shellRecognizer(env.shell).start({ language: null }, () => {});
  const closing = first.cancel();
  const queued = shellRecognizer(env.shell).start({ language: null }, () => {});
  let settled = false;

  queued.cancel();
  queued.cancel().then(() => void (settled = true));
  await Promise.resolve();
  assert.equal(settled, false);
  env.complete();
  await closing;
  await Promise.resolve();
  assert.equal(settled, true);
  assert.equal(env.starts(), 1);
});

test("a failed shell cancellation allows a later microphone start", async () => {
  const env = delayedShell();
  const failures: string[] = [];

  env.shell.cancel = () => Promise.reject(new Error("cannot close"));

  const first = shellRecognizer(env.shell).start({ language: null }, () => {});
  const closing = first.cancel();

  env.complete();
  assert.equal(await closing, false);
  shellRecognizer(env.shell).start({ language: null }, (event) => failures.push(event.kind));
  await Promise.resolve();
  await Promise.resolve();

  assert.equal(env.starts(), 2);
  assert.deepEqual(failures, []);
});

test("a shell cancellation that throws also permits a later start", async () => {
  const env = delayedShell();

  env.shell.cancel = () => {
    throw new Error("cannot close");
  };
  const first = shellRecognizer(env.shell).start({ language: null }, () => {});
  const closing = first.cancel();

  env.complete();
  assert.equal(await closing, false);
  shellRecognizer(env.shell).start({ language: null }, () => {});
  assert.equal(env.starts(), 2);
});

test("a take queued behind a failed cancellation is refused", async () => {
  const env = delayedShell();
  const failures: string[] = [];

  env.shell.cancel = () => Promise.reject(new Error("cannot close"));
  const first = shellRecognizer(env.shell).start({ language: null }, () => {});
  const closing = first.cancel();

  shellRecognizer(env.shell).start({ language: null }, (event) => failures.push(event.kind));
  env.complete();
  assert.equal(await closing, false);
  await Promise.resolve();
  await Promise.resolve();
  assert.equal(env.starts(), 1);
  assert.deepEqual(failures, ["failed"]);
});
