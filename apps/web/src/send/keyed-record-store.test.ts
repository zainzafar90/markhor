import assert from "node:assert/strict";
import { test } from "node:test";

import { readExact } from "../contract/contract-reader.ts";
import { createKeyedRecords, keyOrThrow, throwIfFailed } from "./keyed-record-store.ts";
import { memoryStorage } from "./send-record.ts";

type Note = { id: string; text: string };

const notes = createKeyedRecords<Note>({
  prefix: "test.note:",
  read(value) {
    const record = readExact(value, "note", ["id", "text"]);

    return { id: record.str("id"), text: record.str("text") };
  },
  idOf: (record) => record.id,
});

test("a saved record lists back under its scope only", () => {
  const storage = memoryStorage();
  const key = notes.key("a", "n1");

  assert.deepEqual(notes.save(storage, key, { id: "n1", text: "hi" }), { kind: "saved", key });
  assert.deepEqual(notes.list(storage, "a"), [
    { kind: "valid", key, record: { id: "n1", text: "hi" } },
  ]);
  assert.deepEqual(notes.list(storage, "b"), []);
});

test("a value that is not the record is broken, with its raw text kept", () => {
  const storage = memoryStorage();

  storage.setItem(notes.key("a", "n1"), "{not json");

  const [only] = notes.list(storage);

  assert.equal(only?.kind, "broken");
  assert.equal(only?.kind === "broken" ? only.raw : "", "{not json");
});

test("a key that does not end with the record's id is broken", () => {
  const storage = memoryStorage();

  storage.setItem(notes.key("a", "other"), JSON.stringify({ id: "n1", text: "hi" }));

  assert.equal(notes.list(storage)[0]?.kind, "broken");
});

test("a key without a scope is broken", () => {
  const storage = memoryStorage();

  storage.setItem("test.note::n1", JSON.stringify({ id: "n1", text: "hi" }));

  assert.equal(notes.list(storage)[0]?.kind, "broken");
});

test("a missing key reads as null, not as broken", () => {
  assert.equal(notes.get(memoryStorage(), notes.key("a", "n1")), null);
});

test("a full or blocked storage is a failed result, and the throwing helpers throw it", () => {
  const error = new Error("quota");
  const full = {
    setItem: () => {
      throw error;
    },
    removeItem: () => {
      throw error;
    },
  };
  const saved = notes.save(full, notes.key("a", "n1"), { id: "n1", text: "hi" });
  const removed = notes.remove(full, notes.key("a", "n1"));

  assert.deepEqual(saved, { kind: "failed", error });
  assert.deepEqual(removed, { kind: "failed", error });
  assert.throws(() => keyOrThrow(saved), error);
  assert.throws(() => throwIfFailed(removed), error);
});
