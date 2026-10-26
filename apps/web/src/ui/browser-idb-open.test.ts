import assert from "node:assert/strict";
import { test } from "node:test";

import { openIdb, type IdbOpen } from "./browser-idb-open.ts";

function options(factory: IdbOpen<string>["factory"], why: unknown[]): IdbOpen<string> {
  return {
    factory,
    name: "n",
    version: 1,
    upgrade: () => {},
    portFor: () => "port",
    unavailable: (reason) => {
      why.push(reason);

      return null;
    },
  };
}

test("a missing factory is unavailable, not an error", async () => {
  const why: unknown[] = [];

  assert.equal(await openIdb(options(undefined, why)), null);
  assert.deepEqual(why, ["indexedDB is undefined"]);
});

test("an open that throws is unavailable with its reason", async () => {
  const why: unknown[] = [];
  const boom = new Error("private mode");
  const factory = {
    open: (): never => {
      throw boom;
    },
  };

  assert.equal(await openIdb(options(factory, why)), null);
  assert.deepEqual(why, [boom]);
});

test("an open error is unavailable", async () => {
  const why: unknown[] = [];
  class FailedOpen extends EventTarget {
    error = null;

    get result(): IDBDatabase {
      throw new Error("no database on a failed open");
    }
  }

  const request = new FailedOpen();
  const pending = openIdb(options({ open: () => request }, why));

  request.dispatchEvent(new Event("error"));

  assert.equal(await pending, null);
  assert.deepEqual(why, [null]);
});
