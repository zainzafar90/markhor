import assert from "node:assert/strict";
import { test } from "node:test";

import {
  FRECENCY_KEY,
  FRECENCY_LIMIT,
  frecencyScore,
  parseFrecency,
  readFrecency,
  recordUse,
  serializeFrecency,
  writeFrecency,
  type FrecencyTable,
} from "./palette-frecency.ts";

const NOW = Date.parse("2026-10-25T12:00:00Z");
const DAY = 86_400_000;

test("recent use weighs more than old use", () => {
  assert.equal(frecencyScore({ count: 4, last: NOW - DAY }, NOW), 4);
  assert.equal(frecencyScore({ count: 4, last: NOW - 20 * DAY }, NOW), 2);
  assert.equal(frecencyScore({ count: 4, last: NOW - 400 * DAY }, NOW), 0.4);
  assert.equal(frecencyScore(undefined, NOW), 0);
});

test("the table stays bounded and keeps the newest pick", () => {
  let table: FrecencyTable = new Map();

  for (let index = 0; index < FRECENCY_LIMIT; index += 1) {
    table = recordUse(table, `chat:${index}`, NOW - 200 * DAY);
    table = recordUse(table, `chat:${index}`, NOW - 200 * DAY);
  }

  table = recordUse(table, "chat:new", NOW);

  assert.equal(table.size, FRECENCY_LIMIT);
  assert.deepEqual(table.get("chat:new"), { count: 1, last: NOW });
});

test("round trip; junk and oversized entries are dropped", () => {
  const table = recordUse(recordUse(new Map(), "a", NOW), "a", NOW);

  assert.deepEqual(parseFrecency(serializeFrecency(table), NOW), table);

  const junk = JSON.stringify({
    ok: [2, NOW],
    bad: [0, NOW],
    worse: "x",
    [`${"k".repeat(201)}`]: [1, 1],
  });

  assert.deepEqual([...parseFrecency(junk, NOW).keys()], ["ok"]);
});

test("throwing storage reads empty and never throws on write", () => {
  const broken = {
    getItem: (): string | null => {
      throw new Error("denied");
    },
    setItem: (): void => {
      throw new Error("denied");
    },
  };
  const warn = console.warn;

  console.warn = () => {};

  try {
    assert.equal(readFrecency(broken, NOW).size, 0);
    assert.equal(parseFrecency("{", NOW).size, 0);
    writeFrecency(broken, new Map([["a", { count: 1, last: NOW }]]));
  } finally {
    console.warn = warn;
  }

  const saved = new Map<string, string>();

  writeFrecency(
    { getItem: () => null, setItem: (key, value) => void saved.set(key, value) },
    new Map(),
  );
  assert.equal(saved.get(FRECENCY_KEY), "{}");
});
