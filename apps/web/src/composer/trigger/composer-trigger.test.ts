import assert from "node:assert/strict";
import { test } from "node:test";

import { findTrigger } from "./composer-trigger.ts";

const at = (text: string, composing = false) => findTrigger(text, text.length, composing);

test("a slash at the very start opens commands and knows it is at the start", () => {
  assert.deepEqual(at("/rev"), { kind: "slash", query: "rev", start: 0, end: 4, atStart: true });
  assert.equal(at("  /")?.kind, "slash");
});

test("a slash mid-message is a skill trigger, never at the start", () => {
  const found = at("please run /pdf");

  assert.equal(found?.kind === "slash" && found.atStart, false);
});

test("paths, urls and slashes glued to words never open the menu", () => {
  for (const text of ["/usr/bin", "/a/b", "see https://x.dev/a", "and/or", "x /tmp/"]) {
    assert.equal(at(text), null, text);
  }
});

test("text inside code fences or inline code never opens a menu", () => {
  assert.equal(at("```\n/rev"), null);
  assert.equal(at("try `@src"), null);
  assert.equal(at("```\ncode\n```\n/rev")?.kind, "slash");
  assert.equal(at("done `x` @sr")?.kind, "mention");
});

test("tilde fences and double-backtick spans are code too", () => {
  assert.equal(at("~~~\n@src"), null);
  assert.equal(at("~~~\ncode\n~~~\n@src")?.kind, "mention");
  assert.equal(at("````\n```\n/rev"), null);
  assert.equal(at("``a ` @sr"), null);
  assert.equal(at("``a ` b`` @sr")?.kind, "mention");
});

test("ime composition opens nothing even for a slash or at sign", () => {
  assert.equal(at("/", true), null);
  assert.equal(at("@", true), null);
});

test("an at sign after a space starts a mention but an email does not", () => {
  assert.deepEqual(at("look at @src/ma"), { kind: "mention", query: "src/ma", start: 8, end: 15 });
  assert.equal(at("mail me@host.com"), null);
  assert.equal(at("see (@src")?.kind, "mention");
});

test("a caret before a path's second slash still opens nothing", () => {
  assert.equal(findTrigger("/usr/bin", 4, false), null);
});

test("a mention query keeps path spaces but closes on an empty space or a new line", () => {
  assert.equal(at("@src/a b")?.kind, "mention");
  assert.equal(at("@src/a ")?.query, "src/a ");
  assert.equal(at("@ "), null);
  assert.equal(at("@src\nmore"), null);
});

test("the slash token after the caret is replaced too", () => {
  const found = findTrigger("/review now", 3, false);

  assert.deepEqual(found, { kind: "slash", query: "re", start: 0, end: 7, atStart: true });
});

test("the mention token after the caret is replaced too", () => {
  const found = findTrigger("@src/app.ts now", 6, false);

  assert.deepEqual(found, { kind: "mention", query: "src/a", start: 0, end: 11 });
  assert.equal(findTrigger("@src@other", 4, false)?.end, 4);
});

test("a dollar at a word start opens skills", () => {
  assert.deepEqual(at("use $pd"), { kind: "skill", query: "pd", start: 4, end: 7 });
  assert.equal(at("$")?.kind, "skill");
});

test("prices, shell variables glued to words and code never open skills", () => {
  for (const text of ["costs $5", "a$b", "echo $HOME/bin", "`$pdf"]) {
    assert.equal(at(text), null, text);
  }
});

test("a hash opens pull requests; C#, anchors and code never do", () => {
  assert.deepEqual(at("see #12"), { kind: "pr", query: "12", start: 4, end: 7 });
  assert.equal(at("#")?.kind, "pr");

  for (const text of ["C#", "a#1", "see https://x.dev/#top", "`#12", "# "]) {
    assert.equal(at(text), null, text);
  }
});
