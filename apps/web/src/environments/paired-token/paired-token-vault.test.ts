import assert from "node:assert/strict";
import { test } from "node:test";

import { loadPairings, PAIRINGS_KEY, savePairings } from "../environment-pairing.ts";
import { initializePairedTokens, reloadPairedTokens } from "./paired-token-init.ts";
import { memoryStorage } from "../../send/send-record.ts";

const URL_A = "https://a.example";
const URL_B = "https://b.example";

function storedTokens(storage: ReturnType<typeof memoryStorage>): string[] {
  const raw = storage.getItem(PAIRINGS_KEY) ?? "[]";

  return (JSON.parse(raw) as { token: string }[]).map((pairing) => pairing.token);
}

test("paired tokens move to the Keychain, then leave storage", async () => {
  const items = new Map<string, string>();
  const storage = memoryStorage();
  const previous = Reflect.get(globalThis, "window");

  Reflect.set(globalThis, "window", {
    __markhorShell: {
      mac: true,
      pairedToken: {
        read: async (url: string) => items.get(url) ?? null,
        save: async (url: string, token: string | null) => {
          if (token === null) {
            items.delete(url);
          } else {
            items.set(url, token);
          }
        },
      },
    },
  });

  try {
    storage.setItem(PAIRINGS_KEY, JSON.stringify([{ url: URL_A, token: "fake-a" }]));
    await initializePairedTokens(() => storage);
    assert.deepEqual(storedTokens(storage), [""]);
    assert.equal(items.get(URL_A), "fake-a");

    const loaded = loadPairings(() => storage);

    assert.deepEqual(loaded.kind === "ok" && loaded.pairings.map((p) => p.token), ["fake-a"]);

    savePairings(() => storage, [{ url: URL_B, token: "fake-b" }]);
    await new Promise((resolve) => setTimeout(resolve, 0));
    assert.deepEqual(storedTokens(storage), [""]);
    assert.equal(items.get(URL_B), "fake-b");
    assert.equal(items.has(URL_A), false);
  } finally {
    Reflect.set(globalThis, "window", previous);
  }
});

function withVault(
  items: Map<string, string>,
  hold: { url: string; until: Promise<void> } | null,
  run: () => Promise<void>,
): Promise<void> {
  const previous = Reflect.get(globalThis, "window");

  Reflect.set(globalThis, "window", {
    __markhorShell: {
      mac: true,
      pairedToken: {
        read: async (url: string) => items.get(url) ?? null,
        save: async (url: string, token: string | null) => {
          if (url === hold?.url) {
            await hold.until;
          }

          if (token === null) {
            items.delete(url);
          } else {
            items.set(url, token);
          }
        },
      },
    },
  });

  return run().finally(() => Reflect.set(globalThis, "window", previous));
}

const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

test("an older settlement keeps a newer pairing's Keychain token", async () => {
  const items = new Map<string, string>();
  const storage = memoryStorage();
  const gate = Promise.withResolvers<void>();

  await withVault(items, { url: URL_A, until: gate.promise }, async () => {
    await initializePairedTokens(() => storage);
    savePairings(() => storage, [{ url: URL_A, token: "fake-a" }]);
    savePairings(() => storage, [{ url: URL_B, token: "fake-b" }]);
    await tick();
    gate.resolve();
    await tick();

    assert.equal(items.get(URL_B), "fake-b");
    assert.equal(items.has(URL_A), false);
    assert.deepEqual(storedTokens(storage), [""]);
  });
});

test("a token another window replaced wins over the held one", async () => {
  const items = new Map<string, string>();
  const storage = memoryStorage();

  storage.setItem(PAIRINGS_KEY, JSON.stringify([{ url: URL_A, token: "fake-old" }]));

  await withVault(items, null, async () => {
    await initializePairedTokens(() => storage);
    items.set(URL_A, "fake-new");

    const reloaded = await reloadPairedTokens(() => storage);

    assert.deepEqual(reloaded.kind === "ok" && reloaded.pairings.map((p) => p.token), ["fake-new"]);
    assert.deepEqual(storedTokens(storage), [""]);
  });
});

class CountingItems extends Map<string, string> {
  writes = 0;

  override set(url: string, token: string): this {
    this.writes += 1;
    return super.set(url, token);
  }
}

test("a queued settlement never writes back a token replaced meanwhile", async () => {
  const items = new CountingItems();
  const storage = memoryStorage();
  const gate = Promise.withResolvers<void>();

  await withVault(items, { url: URL_B, until: gate.promise }, async () => {
    await initializePairedTokens(() => storage);
    savePairings(() => storage, [{ url: URL_B, token: "fake-b" }]);
    savePairings(
      () => storage,
      [
        { url: URL_B, token: "fake-b" },
        { url: URL_A, token: "fake-old" },
      ],
    );
    await tick();

    items.set(URL_A, "fake-new");
    storage.setItem(
      PAIRINGS_KEY,
      JSON.stringify([
        { url: URL_B, token: "fake-b" },
        { url: URL_A, token: "" },
      ]),
    );
    await reloadPairedTokens(() => storage);
    const before = items.writes;

    gate.resolve();
    await tick();
    await tick();

    assert.equal(items.get(URL_A), "fake-new");
    assert.ok(items.writes - before <= 1);
    const loaded = loadPairings(() => storage);
    assert.deepEqual(loaded.kind === "ok" && loaded.pairings.map((p) => p.token), [
      "fake-b",
      "fake-new",
    ]);
  });
});
