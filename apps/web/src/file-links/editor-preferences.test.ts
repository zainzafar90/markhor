import assert from "node:assert/strict";
import { test } from "node:test";

import { readEditor, readSshHost, saveEditor, saveSshHost, siteFor } from "./editor-preferences.ts";
import { isLocalEnvironment, suggestedSshHost } from "./editor-site.ts";

function memory(): Pick<Storage, "getItem" | "setItem" | "removeItem"> {
  const data = new Map<string, string>();

  return {
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => void data.set(key, value),
    removeItem: (key) => void data.delete(key),
  };
}

const broken = {
  getItem: (): string | null => {
    throw new Error("blocked");
  },
  setItem: (): void => {
    throw new Error("blocked");
  },
  removeItem: (): void => {
    throw new Error("blocked");
  },
};

test("VS Code is the editor until another is chosen", () => {
  const storage = memory();

  assert.equal(readEditor(storage), "vscode");
  assert.equal(saveEditor(storage, "zed"), true);
  assert.equal(readEditor(storage), "zed");
  assert.equal(saveEditor(storage, "none"), true);
  assert.equal(readEditor(storage), "none");
});

test("an unknown stored editor falls back to the default, not to a guess", () => {
  const storage = memory();

  storage.setItem("markhor.editor", "emacs");

  assert.equal(readEditor(storage), "vscode");
});

test("unreadable storage reads as the default and reports a failed save", () => {
  assert.equal(readEditor(broken), "vscode");
  assert.equal(readEditor(null), "vscode");
  assert.equal(saveEditor(broken, "zed"), false);
  assert.equal(saveSshHost(null, "http://vps:7420", "vps"), false);
});

test("each environment keeps its own ssh host", () => {
  const storage = memory();

  saveSshHost(storage, "http://vps:7420", "work-vps");
  saveSshHost(storage, "http://other:7420", "other");

  assert.equal(readSshHost(storage, "http://vps:7420"), "work-vps");
  assert.equal(readSshHost(storage, "http://other:7420"), "other");

  saveSshHost(storage, "http://vps:7420", "  ");

  assert.equal(readSshHost(storage, "http://vps:7420"), null);
});

test("this device is local only when the server is on a loopback origin", () => {
  for (const key of ["http://127.0.0.1:7420", "http://localhost:7420", "http://[::1]:7420"]) {
    assert.equal(isLocalEnvironment(key), true, key);
  }

  for (const key of [
    "https://markhor.example.com",
    "http://100.64.0.2:7420",
    "http://127.0.0.1.evil.com",
    "http://127.0.0.1:7420/v1/peers/mac",
    "not a url",
  ]) {
    assert.equal(isLocalEnvironment(key), false, key);
  }
});

test("the ssh host is prefilled from the pair url host", () => {
  assert.equal(suggestedSshHost("http://mac.tailnet.ts.net:7420"), "mac.tailnet.ts.net");
  assert.equal(suggestedSshHost("http://127.0.0.1:7420"), "");
  assert.equal(suggestedSshHost("http://127.0.0.1:7420/v1/peers/mac"), "");
  assert.equal(suggestedSshHost("not a url"), "");
});

test("a site is local, remote with a host, or missing its host", () => {
  const storage = memory();
  const vps = "http://vps.example.com:7420";

  assert.deepEqual(siteFor(storage, "http://localhost:7420"), { kind: "local" });
  assert.deepEqual(siteFor(storage, vps), { kind: "remote", host: "vps.example.com" });

  saveSshHost(storage, vps, "work-vps");

  assert.deepEqual(siteFor(storage, vps), { kind: "remote", host: "work-vps" });
  assert.deepEqual(siteFor(storage, "http://localhost:7420/v1/peers/mac"), {
    kind: "needs-host",
  });
});
