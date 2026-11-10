import assert from "node:assert/strict";
import { test } from "node:test";

import { memoryStorage } from "../send/send-record.ts";
import { moveTokenToVault, type TokenVault } from "./desktop-token-vault.ts";

const KEY = "markhor.token";

type FakeVault = TokenVault & { steps: string[]; item: string | null };

function fakeVault(options: { failSave?: boolean; readBack?: string } = {}): FakeVault {
  const vault: FakeVault = {
    steps: [],
    item: null,
    async read() {
      vault.steps.push("read");
      return options.readBack ?? vault.item;
    },
    async save(token) {
      vault.steps.push(token === null ? "remove" : "save");

      if (options.failSave) {
        throw new Error("keychain locked");
      }

      vault.item = token;
    },
  };

  return vault;
}

function loggedStorage(steps: string[]): ReturnType<typeof memoryStorage> {
  const storage = memoryStorage();
  const plainRemove = storage.removeItem;

  storage.removeItem = (key) => {
    steps.push("clear");
    plainRemove(key);
  };
  storage.setItem(KEY, "fake-token-a");
  return storage;
}

test("a stored token moves to the vault and the copy is cleared after read-back", async () => {
  const vault = fakeVault();
  const storage = loggedStorage(vault.steps);

  assert.deepEqual(await moveTokenToVault(vault, storage, KEY), {
    kind: "moved",
    token: "fake-token-a",
  });
  assert.equal(vault.item, "fake-token-a");
  assert.equal(storage.getItem(KEY), null);
  assert.deepEqual(vault.steps, ["save", "read", "clear"]);
});

test("a failed Keychain write keeps the stored copy", async () => {
  const vault = fakeVault({ failSave: true });
  const storage = loggedStorage(vault.steps);
  const moved = await moveTokenToVault(vault, storage, KEY);

  assert.equal(moved.kind, "kept");
  assert.match(moved.kind === "kept" ? moved.reason : "", /keychain locked/);
  assert.equal(storage.getItem(KEY), "fake-token-a");
  assert.deepEqual(vault.steps, ["save"]);
});

test("a read-back mismatch keeps the stored copy and never clears it", async () => {
  const vault = fakeVault({ readBack: "fake-token-b" });
  const storage = loggedStorage(vault.steps);
  const moved = await moveTokenToVault(vault, storage, KEY);

  assert.equal(moved.kind, "kept");
  assert.doesNotMatch(moved.kind === "kept" ? moved.reason : "", /fake-token/);
  assert.equal(storage.getItem(KEY), "fake-token-a");
  assert.deepEqual(vault.steps, ["save", "read"]);
});

test("a failed clear keeps the WebView path", async () => {
  const vault = fakeVault();
  const storage = loggedStorage(vault.steps);

  storage.removeItem = () => {
    throw new Error("storage blocked");
  };

  const moved = await moveTokenToVault(vault, storage, KEY);

  assert.equal(moved.kind, "kept");
  assert.equal(storage.getItem(KEY), "fake-token-a");
});

test("with no stored copy the token comes from the vault", async () => {
  const vault = fakeVault();

  vault.item = "fake-token-c";

  assert.deepEqual(await moveTokenToVault(vault, memoryStorage(), KEY), {
    kind: "moved",
    token: "fake-token-c",
  });
  assert.deepEqual(vault.steps, ["read"]);
});
