import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import vm from "node:vm";

const script = readFileSync(new URL("mobile-bridge.js", import.meta.url), "utf8");
const keys = ["markhor.token", "zenro.token", "zenro.environments.v1", "zenro.environments.v2"];

function page(invoke = async () => "saved") {
  class Storage {
    values = new Map();

    getItem(key) {
      return this.values.get(key) ?? null;
    }

    setItem(key, value) {
      this.values.set(key, String(value));
    }

    removeItem(key) {
      this.values.delete(key);
    }
  }

  const localStorage = new Storage();
  const sessionStorage = new Storage();

  for (const storage of [localStorage, sessionStorage]) {
    for (const key of keys) {
      storage.setItem(key, "legacy-secret");
    }
  }

  const window = { localStorage, sessionStorage, __TAURI_INTERNALS__: { invoke } };

  window.top = window;
  vm.runInNewContext(script, { window, Storage, location: { protocol: "https:" }, console });
  return window;
}

test("the mobile bridge purges all legacy credential slots in both storage objects", () => {
  const window = page();

  for (const storage of [window.localStorage, window.sessionStorage]) {
    for (const key of keys) {
      assert.equal(storage.values.has(key), false, key);
      assert.equal(storage.getItem(key), null, key);
    }
  }
});

test("the mobile bridge refuses persisted credential writes but preserves ordinary preferences", () => {
  const window = page();

  for (const storage of [window.localStorage, window.sessionStorage]) {
    for (const key of keys) {
      assert.throws(() => storage.setItem(key, "new-secret"), /keychain|additional servers/i);
      assert.equal(storage.values.has(key), false, key);
    }

    storage.setItem("theme", "dark");
    assert.equal(storage.getItem("theme"), "dark");
  }
});

test("credentials use read IPC and durable writes propagate native failures", async () => {
  const calls = [];
  const window = page(async (command, args) => {
    calls.push([command, args]);

    if (command === "mobile_store_token") {
      throw new Error("keychain locked");
    }

    return "saved";
  });

  assert.equal(window.__markhorShell.mobile, true);
  assert.equal(await window.__markhorShell.readToken(), "saved");
  await assert.rejects(window.__markhorShell.storeToken("new"), /keychain locked/);
  assert.deepEqual(
    calls.map(([command]) => command),
    ["mobile_page_token", "mobile_store_token"],
  );
});

test("storage cleanup failure keeps mobile detection and refuses credential reads", async () => {
  class Storage {
    removeItem() {
      throw new Error("storage blocked");
    }
  }

  const window = {
    localStorage: new Storage(),
    sessionStorage: new Storage(),
    __TAURI_INTERNALS__: { invoke: async () => "must-not-read" },
  };

  window.top = window;
  vm.runInNewContext(script, { window, Storage, location: { protocol: "https:" }, console });
  assert.equal(window.__markhorShell.mobile, true);
  await assert.rejects(window.__markhorShell.readToken(), /legacy credentials/);
});
