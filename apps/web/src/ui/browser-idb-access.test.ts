import assert from "node:assert/strict";
import { test } from "node:test";

import { accessIdb } from "./browser-idb-open.ts";

class RefusedOpen extends EventTarget {
  error = new DOMException("blocked by another tab");

  get result(): IDBDatabase {
    throw new Error("no result after an error");
  }
}

const REFUSING = {
  open() {
    const request = new RefusedOpen();

    queueMicrotask(() => request.dispatchEvent(new Event("error")));
    return request;
  },
};

const options = { name: "db", version: 1, upgrade: () => undefined, portFor: () => "port" };

test("no IndexedDB reads as absent: nothing was ever kept", async () => {
  assert.deepEqual(await accessIdb({ ...options, factory: undefined }), { kind: "absent" });
});

test("a database that refuses to open reads as blocked, with the reason", async () => {
  assert.deepEqual(await accessIdb({ ...options, factory: REFUSING }), {
    kind: "blocked",
    reason: "blocked by another tab",
  });
});
