import assert from "node:assert/strict";
import { test } from "node:test";

import * as auth from "./auth-token.ts";
import { memoryStorage, type StorageLike } from "../send/send-record.ts";

function withGlobals(
  shell: unknown,
  storage: StorageLike,
  run: () => Promise<void>,
): Promise<void> {
  const previousWindow = Reflect.get(globalThis, "window");
  const previousStorage = Reflect.get(globalThis, "localStorage");

  Reflect.set(globalThis, "localStorage", storage);
  Reflect.set(globalThis, "window", shell === undefined ? {} : { __markhorShell: shell });

  return run().finally(() => {
    Reflect.set(globalThis, "window", previousWindow);
    Reflect.set(globalThis, "localStorage", previousStorage);
  });
}

/* runs first: later tests switch the module on */
test("the browser path keeps its token in WebView storage", async () => {
  const storage = memoryStorage();

  await withGlobals(undefined, storage, async () => {
    await auth.initializeDesktopToken();
    await auth.storeToken(" fake-browser ");
    assert.equal(storage.getItem("markhor.token"), "fake-browser");
    assert.equal(auth.readStoredToken(), "fake-browser");
    await auth.clearToken();
    assert.equal(storage.getItem("markhor.token"), null);
  });
});

test("the Mac app moves the token to the Keychain and signs out by removing it", async () => {
  const storage = memoryStorage();
  const saves: (string | null)[] = [];
  let item: string | null = null;
  const shell = {
    mac: true,
    token: {
      read: async () => item,
      save: async (token: string | null) => {
        saves.push(token);
        item = token;
      },
    },
  };

  storage.setItem("markhor.token", "fake-legacy");

  await withGlobals(shell, storage, async () => {
    await auth.initializeDesktopToken();
    assert.equal(auth.readStoredToken(), "fake-legacy");
    assert.equal(storage.getItem("markhor.token"), null);

    await auth.storeToken(" fake-next ");
    assert.equal(auth.readStoredToken(), "fake-next");
    assert.equal(storage.length, 0);

    await auth.clearToken();
    assert.equal(auth.readStoredToken(), null);
    assert.equal(item, null);
    assert.deepEqual(saves, ["fake-legacy", "fake-next", null]);
  });
});

test("a window keeps a newer Keychain token that another window saved", async () => {
  const storage = memoryStorage();
  let item: string | null = "fake-old";
  const shell = {
    mac: true,
    token: {
      read: async () => item,
      save: async (token: string | null) => {
        item = token;
      },
    },
  };

  await withGlobals(shell, storage, async () => {
    await auth.initializeDesktopToken();
    item = "fake-newer";

    assert.equal(await auth.clearToken("fake-old"), false);
    assert.equal(item, "fake-newer");
    assert.equal(auth.readStoredToken(), "fake-newer");

    assert.equal(await auth.clearToken("fake-newer"), true);
    assert.equal(item, null);
  });
});
