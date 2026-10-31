import assert from "node:assert/strict";
import { test } from "node:test";

import { harness, THEME } from "./rich-diagram-frame-harness.ts";

test("an idle frame is dropped to free the engine's memory and rebuilt on the next drawing", async (context) => {
  const h = harness(context);
  const drawing = h.client.draw("a", THEME);

  h.ready();
  h.done(h.posted[0]?.id ?? -1);
  await drawing.result;
  h.tick(59_999);
  assert.equal(h.ports[0]?.destroyed, false);
  h.tick(1);
  assert.equal(h.ports[0]?.destroyed, true);

  void h.client.draw("b", THEME);
  assert.equal(h.ports.length, 2);
});

test("a new drawing before the idle time keeps the frame", async (context) => {
  const h = harness(context);
  const first = h.client.draw("a", THEME);

  h.ready();
  h.done(h.posted[0]?.id ?? -1);
  await first.result;
  h.tick(50_000);

  const second = h.client.draw("b", THEME);

  h.done(h.posted[1]?.id ?? -1);
  await second.result;
  h.tick(50_000);

  assert.equal(h.ports.length, 1);
  assert.equal(h.ports[0]?.destroyed, false);
});
