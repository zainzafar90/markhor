import assert from "node:assert/strict";
import { test } from "node:test";

import type { MathResult } from "./rich-math-engine.ts";
import { createMathClient, type MathHandlers, type MathLink } from "./rich-math-client.ts";
import type { MathRequest } from "./rich-math-protocol.ts";

const OK: MathResult = { kind: "ok", root: { tag: "math", attrs: {}, style: {}, children: [] } };

function harness(timeoutMs = 1_000) {
  const sent: MathRequest[] = [];
  let spawned = 0;
  let handlers: MathHandlers | null = null;
  const client = createMathClient({
    timeoutMs,
    spawn(next): MathLink {
      spawned += 1;
      handlers = next;

      return { send: (request) => sent.push(request), terminate: () => undefined };
    },
  });

  return {
    client,
    sent,
    spawns: () => spawned,
    answer(id: number, result: MathResult = OK) {
      handlers?.onResponse({ id, result });
    },
    crash(reason: string) {
      handlers?.onCrash(reason);
    },
  };
}

test("identical formulas in flight share one request, so 200 repeats cost one render", async () => {
  const h = harness();
  const first = h.client.render("x^2", false);
  const second = h.client.render("x^2", false);

  assert.equal(h.sent.length, 1);
  h.answer(h.sent[0]?.id ?? -1);
  assert.deepEqual(await first, OK);
  assert.deepEqual(await second, OK);
});

test("a finished formula is cached, so a remount draws without the worker", async () => {
  const h = harness();
  const pending = h.client.render("x", false);

  h.answer(h.sent[0]?.id ?? -1);
  await pending;

  assert.deepEqual(h.client.peek("x", false), OK);
  assert.deepEqual(await h.client.render("x", false), OK);
  assert.equal(h.sent.length, 1);
});

test("display and inline are different formulas", () => {
  const h = harness();

  void h.client.render("x", false);
  void h.client.render("x", true);

  assert.equal(h.sent.length, 2);
});

test("an invalid formula is cached too, since it fails the same way every time", async () => {
  const h = harness();
  const pending = h.client.render("\\frac{", false);

  h.answer(h.sent[0]?.id ?? -1, { kind: "invalid", message: "bad" });
  await pending;

  assert.equal(h.client.peek("\\frac{", false)?.kind, "invalid");
});

test("a crash fails what was waiting, caches nothing and respawns on the next formula", async () => {
  const h = harness();
  const pending = h.client.render("x", false);

  h.crash("boom");

  const outcome = await pending;

  assert.equal(outcome.kind, "failed");
  assert.equal(h.client.peek("x", false), undefined);

  void h.client.render("y", false);
  assert.equal(h.spawns(), 2);
});

test("a hung engine times out, fails the waiting formulas and respawns", async (context) => {
  context.mock.timers.enable({ apis: ["setTimeout"] });

  const h = harness(500);
  const pending = h.client.render("x", false);

  context.mock.timers.tick(500);

  const outcome = await pending;

  assert.equal(outcome.kind, "failed");
  void h.client.render("y", false);
  assert.equal(h.spawns(), 2);
});

test("a worker that cannot start fails that formula and is not remembered as in flight", async () => {
  let broken = true;
  const client = createMathClient({
    timeoutMs: 1_000,
    spawn() {
      if (broken) {
        throw new Error("no workers here");
      }

      return { send: () => undefined, terminate: () => undefined };
    },
  });
  const outcome = await client.render("x", false);

  assert.equal(outcome.kind, "failed");
  broken = false;
  void client.render("x", false);
  assert.equal(
    await Promise.race([client.render("x", false), Promise.resolve("waiting")]),
    "waiting",
  );
});
