import assert from "node:assert/strict";
import { test } from "node:test";

import { PAIRINGS_KEY, savePairings, settleThenRewrite } from "../environment-pairing.ts";
import { initializePairedTokens } from "./paired-token-init.ts";
import { memoryStorage } from "../../send/send-record.ts";

const URL_A = "https://a.example";
const URL_B = "https://b.example";

/* mirrors the desktop: deletes only the expected token */
function fakeVault(items: Map<string, string>, deleteGate: Promise<void>) {
  return {
    read: async (url: string) => items.get(url) ?? null,
    save: async (url: string, token: string | null, expected?: string) => {
      if (token !== null) {
        items.set(url, token);
        return;
      }

      await deleteGate;

      if (expected === undefined || items.get(url) === expected) {
        items.delete(url);
      }
    },
  };
}

async function cleanupWhileRepaired(repaired: string): Promise<Map<string, string>> {
  const items = new Map([
    [URL_A, "fake-a"],
    [URL_B, "fake-b"],
  ]);
  const storage = memoryStorage();
  const gate = Promise.withResolvers<void>();
  const previous = Reflect.get(globalThis, "window");

  storage.setItem(
    PAIRINGS_KEY,
    JSON.stringify([
      { url: URL_A, token: "" },
      { url: URL_B, token: "" },
    ]),
  );
  Reflect.set(globalThis, "window", {
    __markhorShell: { mac: true, pairedToken: fakeVault(items, gate.promise) },
  });

  try {
    await initializePairedTokens(() => storage);
    savePairings(() => storage, []);
    await new Promise((resolve) => setTimeout(resolve, 0));

    items.set(URL_B, repaired);
    storage.setItem(PAIRINGS_KEY, JSON.stringify([{ url: URL_B, token: "" }]));
    gate.resolve();
    await settleThenRewrite(() => storage);
    return items;
  } finally {
    Reflect.set(globalThis, "window", previous);
  }
}

test("cleanup keeps a server another window re-paired meanwhile", async () => {
  for (const repaired of ["fake-b", "fake-b-new"]) {
    const items = await cleanupWhileRepaired(repaired);

    assert.equal(items.has(URL_A), false);
    assert.equal(items.get(URL_B), repaired);
  }
});
