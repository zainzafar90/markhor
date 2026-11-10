import assert from "node:assert/strict";
import { test } from "node:test";

import { menuCommands, withoutSkills } from "../../../composer/slash/slash-skills-pref.ts";
import { REST_ROWS } from "./rows-w23-settings.ts";

const KEYS: Record<string, string> = {
  "Collapse diff files": "markhor.diff-collapsed",
  "Show skills in the slash menu": "markhor.slash-hide-skills",
};

test("rest rows clear their own saved flag", async () => {
  const data = new Map<string, string>();
  const storage = {
    getItem: (key: string) => data.get(key) ?? null,
    setItem: (key: string, value: string) => void data.set(key, value),
    removeItem: (key: string) => void data.delete(key),
  };

  Object.assign(globalThis, {
    window: {
      localStorage: storage,
      addEventListener: () => undefined,
      removeEventListener: () => undefined,
    },
  });

  try {
    assert.equal(REST_ROWS.length, Object.keys(KEYS).length);

    for (const row of REST_ROWS) {
      const key = KEYS[row.label] ?? "missing";

      data.set(key, "1");
      assert.equal(await row.reset?.(), true, row.label);
      assert.equal(data.has(key), false, row.label);
    }
  } finally {
    Reflect.deleteProperty(globalThis, "window");
  }
});

test("hiding skills keeps plain commands", () => {
  const commands = [
    { name: "a", description: null, kind: "skill" },
    { name: "b", description: null, kind: "command" },
  ] as never;

  assert.deepEqual(
    withoutSkills(commands, true).map((c) => c.name),
    ["b"],
  );
  assert.equal(withoutSkills(commands, false).length, 2);
});

test("the dollar picker keeps skills when slash hides them", () => {
  const commands = [{ name: "pdf", description: null, kind: "skill" }] as never;

  assert.equal(menuCommands("skill", commands, true).length, 1);
  assert.equal(menuCommands("slash", commands, true).length, 0);
});
