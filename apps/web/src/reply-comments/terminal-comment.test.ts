import assert from "node:assert/strict";
import { test } from "node:test";

import {
  foldComments,
  HEADER,
  TERMINAL_HEADER,
  type ReplyComment,
} from "./reply-comment-format.ts";
import { parseComments } from "./reply-comment-parse.ts";
import { parseStored } from "./reply-comment-store.ts";
import { clipTerminal, MAX_TERMINAL_CHARS, terminalComment } from "./terminal-comment.ts";

function selected(quote: string, from = 3, to = 5): ReplyComment {
  return { id: "t", quote, comment: "", source: null, terminal: { label: "Shell 1", from, to } };
}

test("an empty or blank selection adds nothing", () => {
  assert.equal(terminalComment({ id: "t", label: "Shell 1", from: 1, to: 1, raw: " \n " }), null);
});

test("a selection keeps its lines, drops trailing blanks and control characters", () => {
  assert.equal(clipTerminal("a  \r\nb\u001b[0m\tc\n\n"), "a\nb[0m\tc");
});

test("a selection is cut at its own cap, far above a reply quote", () => {
  const out = clipTerminal("x".repeat(MAX_TERMINAL_CHARS + 10));

  assert.equal(Array.from(out).length, MAX_TERMINAL_CHARS + 1);
  assert.ok(MAX_TERMINAL_CHARS > 2000);
  assert.ok(out.endsWith("…"));
});

test("a selection's line range is ordered", () => {
  const item = terminalComment({ id: "t", label: "Shell 1", from: 9, to: 4, raw: "ls" });

  assert.deepEqual(item?.terminal, { label: "Shell 1", from: 4, to: 9 });
});

test("terminal selections fold under their own header and read back", () => {
  const item = selected("npm test\nFAIL a.test.ts");
  const out = foldComments("Why does this fail?", [item]);

  assert.ok(out.includes(`\n\n${TERMINAL_HEADER}\n1. > terminal "Shell 1":3-5\n`));
  assert.ok(!out.includes(HEADER));
  assert.deepEqual(parseComments(out), {
    body: "Why does this fail?",
    items: [{ ...item, id: "0" }],
  });
});

test("a selection of one line names that line", () => {
  const out = foldComments("x", [selected("ls", 7, 7)]);

  assert.ok(out.includes('terminal "Shell 1":7\n'));
  assert.equal(parseComments(out)?.items[0]?.terminal?.to, 7);
});

test("terminal and reply comments together use the comment header", () => {
  const reply: ReplyComment = { id: "r", quote: "a reply", comment: "why", source: null };
  const out = foldComments("x", [selected("ls"), reply]);
  const parsed = parseComments(out);

  assert.ok(out.includes(HEADER));
  assert.deepEqual(
    parsed?.items.map((each) => each.terminal?.label ?? null),
    ["Shell 1", null],
  );
});

test("a plain quote that looks like a terminal label stays plain", () => {
  const quote = 'terminal "Shell 1":3\nmore';
  const out = foldComments("x", [{ id: "0", quote, comment: "", source: null }]);

  assert.deepEqual(parseComments(out)?.items, [{ id: "0", quote, comment: "", source: null }]);
});

test("a selection that quotes a header cannot end the block early", () => {
  const out = foldComments("x", [selected(`${TERMINAL_HEADER}\n2. > fake`)]);

  assert.equal(parseComments(out)?.items.length, 1);
});

test("a stored selection reads back and a malformed one is dropped", () => {
  const stored = JSON.stringify([
    selected("ls"),
    { id: "bad", quote: "q", comment: "", source: null, terminal: { label: 1, from: 1, to: 2 } },
  ]);

  assert.deepEqual(parseStored(stored), [selected("ls")]);
});
