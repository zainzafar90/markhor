import assert from "node:assert/strict";
import { test } from "node:test";

import { withoutSecrets } from "./error-secrets.ts";

/* mirrors crates/mobile-core wire-redact-tests.rs */
function hides(raw: string, secret: string, expected?: string): void {
  const shown = withoutSecrets(raw);

  assert.ok(!shown.includes(secret), `${JSON.stringify(secret)} shown in ${JSON.stringify(shown)}`);
  assert.ok(shown.includes("[hidden]"), shown);

  if (expected !== undefined) {
    assert.equal(shown, expected);
  }
}

function keeps(raw: string): void {
  assert.equal(withoutSecrets(raw), raw);
}

test("urls, keys and prefixed tokens are hidden", () => {
  hides("open http://127.0.0.1:7420/#pair=9f8e7d6c5b4a", "9f8e7d6c5b4a");
  hides("Authorization: Basic dXNlcjpwYXNz", "dXNlcjpwYXNz");
  hides('{"api_key":"abc-def"}', "abc-def", '{"api_key":"[hidden]"}');
  hides("failed with sk-ant-api03-abcdefghijklmnop1234", "abcdefghijklmnop");
  hides("env ghp_16C7e42F292c6912E7710c838347Ae178B4a leaked", "16C7e42F");
  hides(`paired with markhor_${"a1".repeat(6)}_${"b2".repeat(32)} ok`, "markhor_a1");
});

test("counts of tokens and plain text stay readable", () => {
  for (const text of ["max_tokens: 4096", "tokenCount=12", "usage_tokens=9"]) {
    keeps(text);
  }

  for (const text of [
    "Could not reach the server. Try again.",
    "HTTP 503 without a contract error body",
    "no such route",
  ]) {
    keeps(text);
  }
});

test("whitespace around the separator does not hide a secret", () => {
  for (const raw of [
    '{"password" : "puddles"}',
    "password\t=\tpuddles",
    '{"password"\n:\n"puddles"}',
    "token =\r\n puddles",
    "api_key\n= puddles",
  ]) {
    hides(raw, "puddles");
  }
});

test("a header value does not swallow the next line", () => {
  const shown = withoutSecrets("Authorization: \nContent-Type: text/plain");

  assert.ok(shown.includes("Content-Type: text/plain"), shown);
});

test("a quoted secret with spaces is fully masked", () => {
  for (const [raw, tail] of [
    ['password="hunter two three" next', "next"],
    ['{"token": "abc def ghi", "ok": 1}', '"ok": 1'],
    ["api_key = 'one two' tail", "tail"],
  ] as const) {
    const shown = withoutSecrets(raw);

    for (const word of ["two", "three", "def", "ghi", "one"]) {
      assert.ok(!shown.split(/[^A-Za-z0-9]/).includes(word), `${word} shown in ${shown}`);
    }

    assert.ok(shown.includes(tail), shown);
  }
});

test("a space-separated credential flag is hidden", () => {
  hides(
    "markhor pair --token 3f9a1c7e5b2d4a60",
    "3f9a1c7e5b2d4a60",
    "markhor pair --token [hidden]",
  );
  hides("login --password hunter2 now", "hunter2", "login --password [hidden] now");
  hides('login --password "two words" now', "two words", "login --password [hidden] now");
  hides("login --password 'two words'", "two words");
  hides('login --password "cut off by a clip', "cut off");
  hides("run --api-key=abc123xyz", "abc123xyz");
});

test("other flags stay readable", () => {
  for (const line of [
    "run --max-tokens 100 --verbose",
    "git commit --author zain",
    "login --password --verbose",
    "cut a--token value",
    "login --password",
  ]) {
    keeps(line);
  }
});
