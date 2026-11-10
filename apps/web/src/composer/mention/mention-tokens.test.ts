import assert from "node:assert/strict";
import { test } from "node:test";

import { mentionTokens, uniqueMentions, withoutMention } from "./mention-tokens.ts";

test("finds files, folders and quoted paths", () => {
  const found = mentionTokens('see @src/a.ts and @src/ plus @"my dir/b c.md" now');

  assert.deepEqual(
    found.map((token) => [token.path, token.folder]),
    [
      ["src/a.ts", false],
      ["src/", true],
      ["my dir/b c.md", false],
    ],
  );
});

test("an email address is not a mention", () => {
  assert.deepEqual(mentionTokens("me@host.com"), []);
});

test("removal takes one space so words stay apart", () => {
  const text = "fix @a.ts now";
  const [token] = mentionTokens(text);

  assert.ok(token);
  assert.equal(withoutMention(text, token), "fix now");
  assert.equal(withoutMention("@a.ts", { ...token, start: 0, end: 5 }), "");
});

test("repeated mentions show once, in order", () => {
  const paths = uniqueMentions("@a.ts then @b/ then @a.ts").map((token) => token.path);

  assert.deepEqual(paths, ["a.ts", "b/"]);
});

test("text without mentions gives none", () => {
  assert.deepEqual(uniqueMentions("mail me@host.com"), []);
});
