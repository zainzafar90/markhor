import assert from "node:assert/strict";
import { test } from "node:test";

import * as auth from "./auth-token.ts";
import { memoryStorage } from "../send/send-record.ts";

test("the token is kept under both names and read from either", async () => {
  const storage = memoryStorage();
  const previousWindow = Reflect.get(globalThis, "window");
  const previousStorage = Reflect.get(globalThis, "localStorage");

  Reflect.set(globalThis, "localStorage", storage);
  Reflect.set(globalThis, "window", {});

  try {
    await auth.storeToken(" t1 ");
    assert.equal(storage.getItem("markhor.token"), "t1");
    assert.equal(storage.getItem("zenro.token"), "t1");
    storage.removeItem("markhor.token");
    assert.equal(auth.readStoredToken(), "t1");
    await auth.clearToken();
    assert.equal(storage.getItem("zenro.token"), null);
    assert.equal(auth.readStoredToken(), null);
  } finally {
    Reflect.set(globalThis, "window", previousWindow);
    Reflect.set(globalThis, "localStorage", previousStorage);
  }
});
