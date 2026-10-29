import assert from "node:assert/strict";
import { test } from "node:test";

import {
  ONBOARDING_KEY,
  readRecord,
  writeRecord,
  type RecordStorage,
} from "./onboarding-record.ts";

function memory(initial?: string): RecordStorage & { raw(): string | null } {
  const data = new Map<string, string>();

  if (initial !== undefined) {
    data.set(ONBOARDING_KEY, initial);
  }

  return {
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => void data.set(key, value),
    removeItem: (key) => void data.delete(key),
    raw: () => data.get(ONBOARDING_KEY) ?? null,
  };
}

test("a device that never saw onboarding reads as none, not as done", () => {
  assert.deepEqual(readRecord(memory()), { kind: "none" });
});

test("a saved step comes back as it was written, so a reload resumes there", () => {
  const storage = memory();

  assert.equal(writeRecord(storage, { kind: "running", step: "agents" }), true);
  assert.deepEqual(readRecord(storage), { kind: "running", step: "agents" });
});

test("a done device reads as done", () => {
  const storage = memory();

  writeRecord(storage, { kind: "done" });
  assert.deepEqual(readRecord(storage), { kind: "done" });
});

test("a record with an unknown step reads as unreadable, so the gate can refuse to guess", () => {
  const storage = memory('{"v":1,"state":"running","step":"teleport"}');

  assert.equal(readRecord(storage).kind, "unreadable");
});

test("text that is not json reads as unreadable instead of throwing", () => {
  assert.equal(readRecord(memory("{nope")).kind, "unreadable");
});

test("a record from a newer version reads as unreadable rather than as the old shape", () => {
  assert.equal(readRecord(memory('{"v":2,"state":"done"}')).kind, "unreadable");
});

test("storage that throws on read reads as unreadable", () => {
  const blocked: RecordStorage = {
    getItem: () => {
      throw new Error("blocked");
    },
    setItem: () => undefined,
    removeItem: () => undefined,
  };

  assert.equal(readRecord(blocked).kind, "unreadable");
});

test("storage that refuses a write says so, so the caller can keep the step in memory", () => {
  const full: RecordStorage = {
    getItem: () => null,
    setItem: () => {
      throw new Error("quota");
    },
    removeItem: () => undefined,
  };

  assert.equal(writeRecord(full, { kind: "done" }), false);
  assert.equal(writeRecord(null, { kind: "done" }), false);
});

test("an old running record without a mode reads as legacy, so it is never taken for automatic setup", () => {
  const record = readRecord(memory('{"v":1,"state":"running","step":"agents"}'));

  assert.deepEqual(record, { kind: "running", step: "agents" });
});

test("an automatic run keeps its mark across a reload, so it differs from a legacy record", () => {
  const storage = memory();

  writeRecord(storage, { kind: "running", step: "agents", auto: true });
  assert.deepEqual(readRecord(storage), { kind: "running", step: "agents", auto: true });
});

test("a rerun keeps its mark across a reload", () => {
  const storage = memory();

  writeRecord(storage, { kind: "running", step: "agents", rerun: true });
  assert.deepEqual(readRecord(storage), { kind: "running", step: "agents", rerun: true });
});

test("the seen flag survives a write and a read, in a run and once done", () => {
  const storage = memory();

  writeRecord(storage, { kind: "running", step: "done", auto: true, keysSeen: true });
  assert.deepEqual(readRecord(storage), {
    kind: "running",
    step: "done",
    auto: true,
    keysSeen: true,
  });

  writeRecord(storage, { kind: "done", keysSeen: true });
  assert.deepEqual(readRecord(storage), { kind: "done", keysSeen: true });
});

test("a record written without the flag reads without it", () => {
  const storage = memory();

  writeRecord(storage, { kind: "done" });
  assert.deepEqual(readRecord(storage), { kind: "done" });
});
