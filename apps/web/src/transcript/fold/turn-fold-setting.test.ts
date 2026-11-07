import assert from "node:assert/strict";
import { test } from "node:test";

import { readWorkMode } from "./turn-fold-setting.ts";

function storage(value: string | null): Pick<Storage, "getItem" | "setItem" | "removeItem"> {
  return { getItem: () => value, setItem: () => undefined, removeItem: () => undefined };
}

test("work is folded unless the device chose Open", () => {
  assert.equal(readWorkMode(storage(null)), "folded");
  assert.equal(readWorkMode(storage("1")), "open");
  assert.equal(readWorkMode(null), "folded");
});

test("unreadable storage reads as folded", () => {
  const broken = {
    getItem: (): string => {
      throw new Error("blocked");
    },
    setItem: () => undefined,
    removeItem: () => undefined,
  };

  assert.equal(readWorkMode(broken), "folded");
});
