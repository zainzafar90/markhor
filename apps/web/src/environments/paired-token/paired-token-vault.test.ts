import assert from "node:assert/strict";
import { test } from "node:test";

import { loadPairings, PAIRINGS_KEY, savePairings } from "../environment-pairing.ts";
import { initializePairedTokens } from "./paired-token-init.ts";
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
