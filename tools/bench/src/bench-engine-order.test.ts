import assert from "node:assert/strict";
import { test } from "node:test";

import type { Browser } from "playwright";

import { eachEngine, type EngineBrowser } from "./bench-engine.ts";

const lane = (engine: EngineBrowser["engine"]): EngineBrowser => ({
  engine,
  browser: { name: engine } as unknown as Browser,
});

test("every group runner sees engines in the one set order", async () => {
  const seen: string[] = [];

  await eachEngine([lane("webkit"), lane("chromium")], async (_browser, engine) => {
    seen.push(engine);
  });

  assert.deepEqual(seen, ["chromium", "webkit"]);
});
