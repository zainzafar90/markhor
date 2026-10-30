import assert from "node:assert/strict";
import { test } from "node:test";

import * as auth from "./auth-token.ts";
import {
  loadPairings,
  parsePairingLink,
  savePairings,
} from "../environments/environment-pairing.ts";
import { memoryStorage } from "../send/send-record.ts";

test("mobile tokens initialize through IPC and never enter WebView storage", async () => {
  const storage = memoryStorage();
  const writes: (string | null)[] = [];
  const previousWindow = Reflect.get(globalThis, "window");
  const previousStorage = Reflect.get(globalThis, "localStorage");

  Reflect.set(globalThis, "localStorage", storage);
  Reflect.set(globalThis, "window", {
    __markhorShell: {
      mobile: true,
      readToken: async () => "saved",
      storeToken: async (token: string | null) => {
        writes.push(token);
      },
    },
  });

  try {
    assert.equal(typeof auth.initializeMobileToken, "function");
    await auth.initializeMobileToken();
    assert.equal(auth.readStoredToken(), "saved");
    await auth.storeToken(" replacement ");
    assert.equal(auth.readStoredToken(), "replacement");
    assert.equal(storage.getItem("markhor.token"), null);
    await auth.clearToken();
    assert.equal(auth.readStoredToken(), null);
    assert.deepEqual(writes, ["replacement", null]);
  } finally {
    Reflect.set(globalThis, "window", previousWindow);
    Reflect.set(globalThis, "localStorage", previousStorage);
  }
});

test("failed mobile Keychain writes reject without replacing the active token", async () => {
  const previousWindow = Reflect.get(globalThis, "window");
  const previousStorage = Reflect.get(globalThis, "localStorage");

  Reflect.set(globalThis, "localStorage", memoryStorage());
  Reflect.set(globalThis, "window", {
    __markhorShell: {
      mobile: true,
      readToken: async () => "working",
      storeToken: async () => {
        throw new Error("keychain locked");
      },
    },
  });

  try {
    await auth.initializeMobileToken();
    await assert.rejects(auth.storeToken("new"), /keychain locked/);
    assert.equal(auth.readStoredToken(), "working");
  } finally {
    Reflect.set(globalThis, "window", previousWindow);
    Reflect.set(globalThis, "localStorage", previousStorage);
  }
});

test("mobile refuses additional pairing before claiming or touching stored credentials", () => {
  const storage = memoryStorage();
  const previousWindow = Reflect.get(globalThis, "window");
  const pairings = [{ url: "http://remote", token: "secret" }];

  storage.setItem("markhor.environments.v2", JSON.stringify(pairings));
  Reflect.set(globalThis, "window", { __markhorShell: { mobile: true } });

  try {
    const parsed = parsePairingLink("http://remote/#pair=code", "https://current");

    assert.equal(parsed.kind, "invalid");
    assert.match(
      parsed.kind === "invalid" ? parsed.reason : "",
      /additional servers.*unavailable/i,
    );
    assert.deepEqual(
      loadPairings(() => storage),
      { kind: "ok", pairings: [] },
    );
    assert.equal(
      savePairings(() => storage, pairings),
      false,
    );
    assert.equal(storage.getItem("markhor.environments.v2"), JSON.stringify(pairings));
  } finally {
    Reflect.set(globalThis, "window", previousWindow);
  }
});
