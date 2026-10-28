import assert from "node:assert/strict";
import { test } from "node:test";

import { createMockApi } from "../mock/mock-api.ts";
import { memoryStorage } from "../send/send-record.ts";
import type { Pairing } from "./environment-pairing.ts";
import type { EnvironmentSpec } from "./environment-spec.ts";
import { pairingSpecs, type SpecCache } from "./pairing-specs.ts";
import { pairingName } from "./pairing-edit.ts";

function builder() {
  const built: string[] = [];

  return {
    built,
    build(pairing: Pairing): EnvironmentSpec {
      built.push(pairing.url);

      return {
        ref: { key: pairing.url, label: pairingName(pairing), current: false },
        api: createMockApi({ stepDelayMs: 1 }),
        storage: memoryStorage(),
        snapshots: undefined,
      };
    },
  };
}

const MAC = { url: "https://mac:1", token: "secret-token" };

test("the same pairing gives the same spec object each time", () => {
  const cache: SpecCache = new Map();
  const { build, built } = builder();
  const first = pairingSpecs(cache, [MAC], build);
  const second = pairingSpecs(cache, [{ ...MAC }], build);

  assert.equal(first[0], second[0]);
  assert.deepEqual(built, [MAC.url]);
});

test("renaming relabels the spec but keeps the connection behind it", () => {
  const cache: SpecCache = new Map();
  const { build, built } = builder();
  const before = pairingSpecs(cache, [MAC], build)[0];
  const after = pairingSpecs(cache, [{ ...MAC, name: "Work Mac" }], build)[0];

  assert.equal(after?.ref.label, "Work Mac");
  assert.equal(after?.api, before?.api);
  assert.equal(after?.storage, before?.storage);
  assert.deepEqual(built, [MAC.url]);
});

test("a new token builds a new connection", () => {
  const cache: SpecCache = new Map();
  const { build, built } = builder();
  const before = pairingSpecs(cache, [MAC], build)[0];
  const after = pairingSpecs(cache, [{ ...MAC, token: "other" }], build)[0];

  assert.notEqual(after?.api, before?.api);
  assert.equal(built.length, 2);
});

test("a removed or switched-off server leaves nothing in the cache, and no token is a key", () => {
  const cache: SpecCache = new Map();
  const { build } = builder();

  pairingSpecs(cache, [MAC], build);
  assert.deepEqual([...cache.keys()], [MAC.url]);

  assert.deepEqual(pairingSpecs(cache, [{ ...MAC, off: true }], build), []);
  assert.equal(cache.size, 0);
});
