import assert from "node:assert/strict";
import { test } from "node:test";

import { memoryStorage } from "../send/send-record.ts";
import { loadPairings, savePairings, withoutPairing, withPairing } from "./environment-pairing.ts";
import { editPairings } from "./pairing-store.ts";

const A = { url: "https://a:1", token: "ta" };
const B = { url: "https://b:1", token: "tb" };

test("a pairing that finishes later is added to the list as it is now, not as it was", () => {
  const storage = memoryStorage();
  const seenWhenClaimStarted = [A];

  savePairings(() => storage, seenWhenClaimStarted);
  editPairings(
    () => storage,
    seenWhenClaimStarted,
    (now) => withoutPairing(now, A.url),
  );

  const result = editPairings(
    () => storage,
    seenWhenClaimStarted,
    (now) => withPairing(now, B),
  );

  assert.deepEqual(result, { kind: "saved", pairings: [B] });
  assert.deepEqual(
    loadPairings(() => storage),
    { kind: "ok", pairings: [B] },
  );
});

test("an edit in one tab keeps what another tab saved since", () => {
  const storage = memoryStorage();
  const staleInSecondTab = [A];

  savePairings(() => storage, [A]);
  editPairings(
    () => storage,
    [A],
    (now) => withPairing(now, B),
  );

  const result = editPairings(
    () => storage,
    staleInSecondTab,
    (now) => now.map((each) => ({ ...each, name: "x" })),
  );

  assert.equal(result.kind === "saved" && result.pairings.length, 2);
});

test("a refused save is a failure and leaves the stored list as it was", () => {
  const storage = memoryStorage();

  savePairings(() => storage, [A]);

  const setItem = storage.setItem.bind(storage);

  storage.setItem = () => {
    throw new Error("quota");
  };

  const warn = console.warn;

  console.warn = () => {};

  try {
    const result = editPairings(
      () => storage,
      [A],
      (now) => withoutPairing(now, A.url),
    );

    assert.equal(result.kind, "failed");
  } finally {
    console.warn = warn;
    storage.setItem = setItem;
  }

  assert.deepEqual(
    loadPairings(() => storage),
    { kind: "ok", pairings: [A] },
  );
});

test("an unreadable stored list falls back to what this tab holds", () => {
  const storage = memoryStorage();

  storage.setItem("markhor.environments.v2", "junk");

  const result = editPairings(
    () => storage,
    [A],
    (now) => withPairing(now, B),
  );

  assert.deepEqual(result, { kind: "saved", pairings: [A, B] });
});
