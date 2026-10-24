import assert from "node:assert/strict";
import { mock, test } from "node:test";

import { createMarkdownCache } from "./markdown-cache.ts";
import { createMarkdownClient, STREAM_THROTTLE_MS } from "./markdown-client.ts";
import type { MdDocument } from "./markdown-tree.ts";
import type { ParseOutcome, WorkerLink } from "./markdown-worker-link.ts";

type Call = { text: string; done(outcome: ParseOutcome): void };

function fakeLink(): { link: WorkerLink; calls: Call[] } {
  const calls: Call[] = [];

  return { calls, link: { parse: (text, done) => calls.push({ text, done }), restarts: () => 0 } };
}

function docFor(text: string): MdDocument {
  return { blocks: [{ kind: "paragraph", children: [{ kind: "text", text }] }], omitted: 0 };
}

function answer(call: Call | undefined): void {
  assert.ok(call, "expected a parse call");
  call.done({ kind: "parsed", doc: docFor(call.text), bytes: call.text.length * 2 });
}

test("streaming parses at most once per window and the newest text wins", (context) => {
  context.mock.timers.enable({ apis: ["setTimeout", "Date"] });

  const { link, calls } = fakeLink();
  const client = createMarkdownClient({ link });
  const shown: string[] = [];
  const deliver = (parsed: { text: string }): void => {
    shown.push(parsed.text);
  };

  client.render("txt:1", "a", deliver);
  client.render("txt:1", "ab", deliver);
  client.render("txt:1", "abc", deliver);
  assert.deepEqual(
    calls.map((call) => call.text),
    ["a"],
    "only the first text parses at once",
  );

  answer(calls[0]);
  context.mock.timers.tick(STREAM_THROTTLE_MS - 1);
  assert.equal(calls.length, 1, "still inside the window");

  context.mock.timers.tick(1);
  assert.deepEqual(
    calls.map((call) => call.text),
    ["a", "abc"],
    "ab was skipped",
  );

  answer(calls[1]);
  assert.deepEqual(shown, ["a", "abc"]);
});

test("a result the latest text no longer extends is dropped", (context) => {
  context.mock.timers.enable({ apis: ["setTimeout", "Date"] });

  const { link, calls } = fakeLink();
  const client = createMarkdownClient({ link });
  const shown: string[] = [];

  client.render("txt:1", "old reply", (parsed) => shown.push(parsed.text));
  client.render("txt:1", "rewritten", (parsed) => shown.push(parsed.text));
  answer(calls[0]);

  assert.deepEqual(shown, [], "old reply is stale");

  context.mock.timers.tick(STREAM_THROTTLE_MS);
  answer(calls[1]);
  assert.deepEqual(shown, ["rewritten"]);
});

test("an older result never replaces a newer one already shown", () => {
  const { link, calls } = fakeLink();
  const cache = createMarkdownCache();
  const client = createMarkdownClient({ link, cache });
  const shown: string[] = [];

  client.render("txt:1", "ab", (parsed) => shown.push(parsed.text));
  cache.put("abc", docFor("abc"), 6, "txt:1");
  client.render("txt:1", "abc", (parsed) => shown.push(parsed.text));
  answer(calls[0]);

  assert.deepEqual(shown, ["abc"]);
});

test("a cache hit answers without the worker; released slots still fill the cache", () => {
  const { link, calls } = fakeLink();
  const client = createMarkdownClient({ link });
  const unused = mock.fn();

  client.render("txt:1", "hello", unused);
  client.release("txt:1");
  answer(calls[0]);

  assert.equal(unused.mock.callCount(), 0, "a released slot is never called");
  assert.ok(client.peek("hello"));

  const shown: string[] = [];

  client.render("txt:2", "hello", (parsed) => shown.push(parsed.text));
  assert.deepEqual(shown, ["hello"]);
  assert.equal(calls.length, 1);
});

test("a block streamed across switches keeps only its newest prefix", (context) => {
  context.mock.timers.enable({ apis: ["setTimeout", "Date"] });

  const { link, calls } = fakeLink();
  const cache = createMarkdownCache();
  const client = createMarkdownClient({ link, cache });

  for (const text of ["a", "ab", "abc"]) {
    client.render("txt:1", text, () => {});
    answer(calls.at(-1));
    client.release("txt:1");
    context.mock.timers.tick(STREAM_THROTTLE_MS);
  }

  client.render("txt:1", "abcd", () => {});
  client.release("txt:1");
  answer(calls.at(-1));

  assert.equal(cache.size(), 1, "older prefixes are never asked for again");
  assert.ok(client.peek("abcd"));
});

test("a failed parse keeps the plain text and lets newer text parse", (context) => {
  context.mock.timers.enable({ apis: ["setTimeout", "Date"] });

  const { link, calls } = fakeLink();
  const client = createMarkdownClient({ link });
  const shown: string[] = [];

  client.render("txt:1", "bad", (parsed) => shown.push(parsed.text));
  client.render("txt:1", "bad then good", (parsed) => shown.push(parsed.text));
  calls[0]?.done({ kind: "failed", message: "boom" });
  context.mock.timers.tick(STREAM_THROTTLE_MS);
  answer(calls[1]);

  assert.deepEqual(shown, ["bad then good"]);
});
