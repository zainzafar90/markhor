import assert from "node:assert/strict";
import { afterEach, test } from "node:test";

import { readServerOffer, shellServers } from "./shell-servers.ts";

afterEach(() => {
  Reflect.deleteProperty(globalThis, "window");
});

const call = (): Promise<void> => Promise.resolve();

function withShell(shell: unknown): void {
  Reflect.set(globalThis, "window", { __zenroShell: shell });
}

test("a browser tab has no server switching", () => {
  withShell(undefined);

  assert.equal(shellServers(), null);
});

test("the app's bridge offers switching only when both calls are functions", () => {
  withShell({ servers: { offer: call, switchAndPair: call } });
  assert.notEqual(shellServers(), null);

  withShell({ servers: { offer: call } });
  assert.equal(shellServers(), null);
});

test("a saved server's offer carries its saved name", () => {
  assert.deepEqual(readServerOffer({ kind: "known", name: "VPS" }), {
    kind: "known",
    name: "VPS",
  });
});

test("a new server's offer carries the name taken from its host", () => {
  assert.deepEqual(readServerOffer({ kind: "new", default_name: "markhor.ts.net" }), {
    kind: "new",
    defaultName: "markhor.ts.net",
  });
});

test("an offer the app did not shape is refused, not guessed", () => {
  assert.equal(readServerOffer({ kind: "known" }), null);
  assert.equal(readServerOffer({ kind: "new", default_name: 4 }), null);
  assert.equal(readServerOffer({ kind: "other" }), null);
  assert.equal(readServerOffer("known"), null);
  assert.equal(readServerOffer(null), null);
});
