import assert from "node:assert/strict";
import { mock, test } from "node:test";

import { createMarkdownCache } from "./markdown-cache.ts";
import { createMarkdownClient, STREAM_THROTTLE_MS } from "./markdown-client.ts";
import type { ParseInput } from "./markdown-protocol.ts";
import type { MdDocument } from "./markdown-tree.ts";
import type { ParseOutcome, WorkerLink } from "./markdown-worker-link.ts";

type Call = ParseInput & { done(outcome: ParseOutcome): void };

function fakeLink(): { link: WorkerLink; calls: Call[] } {
  const calls: Call[] = [];

  return {
    calls,
    link: { parse: (input, done) => calls.push({ ...input, done }), restarts: () => 0 },
  };
}

function docFor(text: string): MdDocument {
  return {
    blocks: [{ kind: "paragraph", children: [{ kind: "text", text }] }],
    omitted: 0,
    fence: null,
  };
}

function answer(call: Call | undefined): void {
  assert.ok(call, "expected a parse call");
  call.done({ kind: "parsed", doc: docFor(call.text), bytes: call.text.length * 2 });
}

function streamed(text: string): ParseInput {
  return { text, streaming: true };
}

test("streaming parses at most once per window and the newest text wins", (context) => {
  context.mock.timers.enable({ apis: ["setTimeout", "Date"] });

  const { link, calls } = fakeLink();
  const client = createMarkdownClient({ link });
  const shown: string[] = [];
  const deliver = (parsed: { text: string }): void => {
    shown.push(parsed.text);
  };

  client.render("txt:1", streamed("a"), deliver);
  client.render("txt:1", streamed("ab"), deliver);
  client.render("txt:1", streamed("abc"), deliver);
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

  client.render("txt:1", streamed("old reply"), (parsed) => shown.push(parsed.text));
  client.render("txt:1", streamed("rewritten"), (parsed) => shown.push(parsed.text));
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

  client.render("txt:1", streamed("ab"), (parsed) => shown.push(parsed.text));
  cache.put(streamed("abc"), docFor("abc"), 6, "txt:1");
  client.render("txt:1", streamed("abc"), (parsed) => shown.push(parsed.text));
  answer(calls[0]);

  assert.deepEqual(shown, ["abc"]);
});

test("a cache hit answers without the worker; released slots still fill the cache", () => {
  const { link, calls } = fakeLink();
  const client = createMarkdownClient({ link });
  const unused = mock.fn();

  client.render("txt:1", streamed("hello"), unused);
  client.release("txt:1");
  answer(calls[0]);

  assert.equal(unused.mock.callCount(), 0, "a released slot is never called");
  assert.ok(client.peek(streamed("hello")));

  const shown: string[] = [];

  client.render("txt:2", streamed("hello"), (parsed) => shown.push(parsed.text));
  assert.deepEqual(shown, ["hello"]);
  assert.equal(calls.length, 1);
});

test("a block streamed across switches keeps only its newest prefix", (context) => {
  context.mock.timers.enable({ apis: ["setTimeout", "Date"] });

  const { link, calls } = fakeLink();
  const cache = createMarkdownCache();
  const client = createMarkdownClient({ link, cache });

  for (const text of ["a", "ab", "abc"]) {
    client.render("txt:1", streamed(text), () => {});
    answer(calls.at(-1));
    client.release("txt:1");
    context.mock.timers.tick(STREAM_THROTTLE_MS);
  }

  client.render("txt:1", streamed("abcd"), () => {});
  client.release("txt:1");
  answer(calls.at(-1));

  assert.equal(cache.size(), 1, "older prefixes are never asked for again");
  assert.ok(client.peek(streamed("abcd")));
});

test("a failed parse keeps the plain text and lets newer text parse", (context) => {
  context.mock.timers.enable({ apis: ["setTimeout", "Date"] });

  const { link, calls } = fakeLink();
  const client = createMarkdownClient({ link });
  const shown: string[] = [];

  client.render("txt:1", streamed("bad"), (parsed) => shown.push(parsed.text));
  client.render("txt:1", streamed("bad then good"), (parsed) => shown.push(parsed.text));
  calls[0]?.done({ kind: "failed", message: "boom" });
  context.mock.timers.tick(STREAM_THROTTLE_MS);
  answer(calls[1]);

  assert.deepEqual(shown, ["bad then good"]);
});

test("a finished block parses again unmended, then replaces the streamed tree", () => {
  const { link, calls } = fakeLink();
  const client = createMarkdownClient({ link, throttleMs: 0 });
  const shown: boolean[] = [];
  const finished = { text: "Log [INFO]", streaming: false };

  client.render("txt:1", streamed("Log [INFO]"), (parsed) => shown.push(parsed.streaming));
  answer(calls[0]);
  client.render("txt:1", finished, (parsed) => shown.push(parsed.streaming));

  assert.deepEqual(
    calls.map((call) => call.streaming),
    [true, false],
  );

  answer(calls[1]);
  assert.deepEqual(shown, [true, false]);
  assert.ok(client.peek(finished));
  assert.equal(client.peek(streamed("Log [INFO]")), undefined, "the mended tree is dropped");
});

test("a parse made under the old math setting is never shown after the setting changes", (context) => {
  context.mock.timers.enable({ apis: ["setTimeout", "Date"] });

  const { link, calls } = fakeLink();
  const client = createMarkdownClient({ link });
  const shown: Array<boolean | undefined> = [];
  const deliver = (parsed: ParseInput): void => {
    shown.push(parsed.singleDollar);
  };

  client.render("txt:1", { text: "a $b$ c", streaming: false, singleDollar: false }, deliver);
  client.render("txt:1", { text: "a $b$ c", streaming: false, singleDollar: true }, deliver);
  answer(calls[0]);

  assert.deepEqual(shown, [], "the old setting's result is stale");

  context.mock.timers.tick(STREAM_THROTTLE_MS);
  answer(calls[1]);
  assert.deepEqual(shown, [true]);
});
