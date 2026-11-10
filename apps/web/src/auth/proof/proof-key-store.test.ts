import assert from "node:assert/strict";
import { test } from "node:test";

import { withDeviceProof } from "./proof-fetch.ts";
import { addKey, browserProofKey } from "./proof-key-store.ts";

const TOKEN = `markhor_a1b2c3d4e5f6_${"ab".repeat(32)}`;

test("without SubtleCrypto the device stays unbound and requests still go out", async () => {
  const saved = Object.getOwnPropertyDescriptor(globalThis, "crypto");
  const info = console.info;
  const lines: unknown[][] = [];

  Object.defineProperty(globalThis, "crypto", { value: {}, configurable: true });
  Object.defineProperty(globalThis, "window", { value: {}, configurable: true });
  Object.defineProperty(globalThis, "location", {
    value: new URL("http://100.64.0.9:7420/"),
    configurable: true,
  });
  console.info = (...args: unknown[]) => void lines.push(args);

  try {
    assert.equal(await browserProofKey("a1b2c3d4e5f6"), null);

    const sent: Headers[] = [];
    const signed = withDeviceProof(async (_input, init) => {
      sent.push(new Headers(init?.headers));
      return new Response("{}");
    });

    await signed("/v1/x", { headers: { Authorization: `Bearer ${TOKEN}` } });
    assert.equal(sent.length, 1);
    assert.equal(sent[0]!.get("DPoP"), null);
    assert.ok(lines.length <= 1);
  } finally {
    console.info = info;
    Reflect.deleteProperty(globalThis, "location");
    Reflect.deleteProperty(globalThis, "window");
    Object.defineProperty(globalThis, "crypto", saved!);
  }
});

let lastOptions: unknown;

function fakeDb(finish: (tx: EventTarget & { error: DOMException | null }) => void): IDBDatabase {
  const tx = Object.assign(new EventTarget(), { error: null as DOMException | null });
  const objectStore = () => ({ add: () => (queueMicrotask(() => finish(tx)), {}) });

  return {
    transaction: (_store: string, _mode: string, options?: unknown) => (
      (lastOptions = options),
      Object.assign(tx, { objectStore })
    ),
  } as unknown as IDBDatabase;
}

const PAIR = {} as CryptoKeyPair;

test("add resolves only when the transaction completes", async () => {
  let done = false;
  const db = fakeDb((tx) => setTimeout(() => tx.dispatchEvent(new Event("complete")), 5));
  const pending = addKey(db, "d", PAIR).then((value) => ((done = true), value));

  await new Promise((resolve) => setTimeout(resolve, 1));
  assert.equal(done, false);
  assert.equal(await pending, true);
});

test("an aborted transaction rejects instead of reporting a stored key", async () => {
  const db = fakeDb((tx) => tx.dispatchEvent(new Event("abort")));

  await assert.rejects(addKey(db, "d", PAIR));
});

test("a constraint abort means another tab won", async () => {
  const db = fakeDb((tx) => {
    tx.dispatchEvent(new Event("error"));
    tx.error = new DOMException("dup", "ConstraintError");
    tx.dispatchEvent(new Event("abort"));
  });

  assert.equal(await addKey(db, "d", PAIR), false);
});

test("the key write asks for strict durability", async () => {
  const db = fakeDb((tx) => tx.dispatchEvent(new Event("complete")));

  await addKey(db, "d", PAIR);
  assert.deepEqual(lastOptions, { durability: "strict" });
});
