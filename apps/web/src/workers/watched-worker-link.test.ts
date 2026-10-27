import assert from "node:assert/strict";
import { test } from "node:test";

import {
  createWatchedWorker,
  type LostEntry,
  type WatchedHandlers,
} from "./watched-worker-link.ts";

type Req = { id: number; text: string };
type Res = { id: number; text: string };

function rig(timeoutMs = 1_000) {
  const sent: Req[] = [];
  const answered: string[] = [];
  const lost: Array<{ entries: LostEntry<string>[]; cause: string }> = [];
  const handlers: WatchedHandlers<Res>[] = [];
  let terminated = 0;
  const worker = createWatchedWorker<Req, Res, string>({
    spawn(next) {
      handlers.push(next);

      return { send: (request) => sent.push(request), terminate: () => (terminated += 1) };
    },
    timeoutMs,
    stallReason: "stopped answering",
    onAnswer: (entry, response) => answered.push(`${entry}:${response.text}`),
    onLost: (entries, _reason, cause) => lost.push({ entries: [...entries], cause }),
  });

  return { worker, sent, answered, lost, handlers, terminated: () => terminated };
}

test("a response reaches the entry registered under its id", () => {
  const r = rig();

  r.worker.submit("a", (id) => ({ id, text: "x" }));
  r.handlers[0]?.onResponse({ id: r.sent[0]?.id ?? -1, text: "done" });

  assert.deepEqual(r.answered, ["a:done"]);
});

test("a stalled worker is terminated and its entries come back oldest first", (context) => {
  context.mock.timers.enable({ apis: ["setTimeout"] });

  const r = rig(500);

  r.worker.submit("a", (id) => ({ id, text: "1" }));
  r.worker.submit("b", (id) => ({ id, text: "2" }));
  context.mock.timers.tick(500);

  assert.equal(r.terminated(), 1);
  assert.equal(r.lost[0]?.cause, "stalled");
  assert.deepEqual(
    r.lost[0]?.entries.map((each) => each.entry),
    ["a", "b"],
  );
});

test("a late message from a replaced worker is ignored", () => {
  const r = rig();

  r.worker.submit("a", (id) => ({ id, text: "1" }));
  r.handlers[0]?.onCrash("boom");
  r.worker.submit("b", (id) => ({ id, text: "2" }));
  r.handlers[0]?.onResponse({ id: r.sent[1]?.id ?? -1, text: "stale" });
  r.handlers[0]?.onCrash("again");

  assert.equal(r.handlers.length, 2);
  assert.deepEqual(r.answered, []);
  assert.equal(r.lost.length, 1);
});

test("a worker that cannot take the request leaves nothing registered", () => {
  const r = createWatchedWorker<Req, Res, string>({
    spawn() {
      throw new Error("no workers here");
    },
    timeoutMs: 1_000,
    stallReason: "stopped answering",
    onAnswer: () => assert.fail("nothing was sent"),
    onLost: () => assert.fail("nothing was waiting"),
  });

  assert.throws(() => r.submit("a", (id) => ({ id, text: "1" })), /no workers here/);
});
