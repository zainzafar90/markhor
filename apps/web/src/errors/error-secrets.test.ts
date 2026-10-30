import assert from "node:assert/strict";
import { test } from "node:test";

import { withoutSecrets } from "./error-secrets.ts";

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

test("bearer tokens and Authorization headers are hidden", () => {
  hides(
    "request failed: Bearer eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxIn0.c2lnbmF0dXJl",
    "eyJhbGciOiJIUzI1NiJ9",
    "request failed: Bearer [hidden]",
  );
  hides("Authorization: Basic dXNlcjpwYXNzd29yZA==", "dXNlcjpwYXNzd29yZA==");
  hides(
    '{"authorization":"token ghp_16C7e42F292c6912E7710c838347Ae178B4a"}',
    "ghp_16C7e42F",
    '{"authorization":"[hidden]"}',
  );
});

test("URL query strings, fragments and userinfo are hidden; host and path stay", () => {
  hides(
    "GET https://api.example.com/v1/runs?token=abc123&page=2 failed (401).",
    "abc123",
    "GET https://api.example.com/v1/runs?[hidden] failed (401).",
  );
  hides("open http://127.0.0.1:7420/#token=9f8e7d6c5b4a", "9f8e7d6c5b4a");
  hides(
    "fatal: unable to access 'https://zain:ghp_secretvalue@github.com/z/markhor.git/'",
    "ghp_secretvalue",
    "fatal: unable to access 'https://[hidden]@github.com/z/markhor.git/'",
  );
});

test("values of secret-named keys are hidden", () => {
  hides("password=hunter2 rejected", "hunter2", "password=[hidden] rejected");
  hides('{"api_key": "abc-def-123", "user": "zain"}', "abc-def-123");
  hides("x-api-key: k1x2y3z4", "k1x2y3z4");
  hides("aws_secret_access_key = wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY", "wJalrXUtnFEMI");
  hides("Set-Cookie: sid=31d4d96e407aad42; Path=/", "31d4d96e407aad42");
  keeps("max_tokens: 4096 exceeded; input_tokens=120");
});

test("a cookie header is hidden whole, every cookie in it", () => {
  hides("Cookie: theme=dark; session=9f8e7d6c5b4a3f2e", "9f8e7d6c5b4a3f2e", "Cookie: [hidden]");
  hides(
    '{"cookie":"theme=dark; session=9f8e7d6c5b4a", "user": "zain"}',
    "9f8e7d6c5b4a",
    '{"cookie":"[hidden]", "user": "zain"}',
  );
});

test("a raw cookie header hides its whole line, quoted cookies too", () => {
  hides('Cookie: theme="dark"; session=9f8e7d6c5b4a3f2e', "9f8e7d6c5b4a3f2e", "Cookie: [hidden]");
  hides('Set-Cookie: session="a1b2c3"; HttpOnly', "a1b2c3", "Set-Cookie: [hidden]");
});

test("a quoted secret is hidden whole, spaces and all", () => {
  hides('password="correct horse battery"', "horse", 'password="[hidden]"');
  hides("failed: password='two words' for zain", "words", "failed: password='[hidden]' for zain");
  hides(
    '{"client_secret": "a b c", "user": "zain"}',
    " b ",
    '{"client_secret": "[hidden]", "user": "zain"}',
  );
});

test("a numeric credential is still a credential", () => {
  hides("password=123456 rejected", "123456", "password=[hidden] rejected");
  hides("access_token=987654321", "987654321", "access_token=[hidden]");
});

/* rule: "tokens" counts stay; "token" credentials hide */
test("token counts keep their values, even NaN; token credentials are hidden", () => {
  keeps("max_tokens: NaN is not a number");
  keeps("max_output_tokens=0, tokens_used: 12, total_tokens=99, token_count: 3");
  keeps('{"input_tokens": 120, "cached_tokens": NaN}');
  hides("token: abc-def-ghi", "abc-def-ghi", "token: [hidden]");
  hides("refresh_token=12345", "12345", "refresh_token=[hidden]");
});

test("a count-like name never exempts a credential marker", () => {
  hides('access_tokens="secret-value"', "secret-value", 'access_tokens="[hidden]"');
  hides('secret_token_limit="secret-value"', "secret-value", 'secret_token_limit="[hidden]"');
  hides('password_tokens="secret-value"', "secret-value", 'password_tokens="[hidden]"');
  keeps("maxTokens: 10, prompt_tokens=5, cache_read_input_tokens: 0");
});

test("API keys of common shapes are hidden without a label", () => {
  const keys = [
    "sk-ant-api03-AbCdEfGhIjKlMnOpQrStUvWx",
    "sk-proj-1234567890abcdefABCDEF",
    "sk_live_4eC39HqLyjWDarjtT1zdp7dc",
    "github_pat_11ABCDEFG0123456789_abcdefghij",
    "glpat-xYz123AbC456dEf789gHi",
    "xoxb-123456789012-1234567890123-AbCdEfGh",
    "AIzaSyD-9tSrke72PouQMnMX-a7eZSW0jkFMBWY",
    "AKIAIOSFODNN7EXAMPLE",
    "npm_abcdefghijklmnopqrstuvwxyz0123456789",
    `markhor_${"a1".repeat(6)}_${"b2".repeat(32)}`,
  ];

  for (const key of keys) {
    hides(`adapter said: ${key} is invalid`, key);
  }
});

test("long random-looking runs are hidden, even in a path", () => {
  hides("secret wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY leaked", "bPxRfiCYEXAMPLEKEY");
  hides("unknown key dGhpc2lzYXNlY3JldHRva2VuMTIzNDU2.", "dGhpc2lzYXNlY3JldHRva2VuMTIzNDU2");
  hides("GET /v1/keys/Zx81kQp2LmN7vB4tY9wE3rU6sA0d", "Zx81kQp2LmN7vB4tY9wE3rU6sA0d");
});

test("ids, commit hashes, paths and identifiers stay readable", () => {
  keeps("conversation 3f2a9c1e-8b4d-4e6f-a1b2-c3d4e5f60718 not found");
  keeps("block 3f2a9c1e-8b4d-4e6f-a1b2-c3d4e5f60718/0d9e8f7a-6b5c-4d3e-a2f1-0e9d8c7b6a59 missing");
  keeps("fatal: bad object 9423f88c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f60");
  keeps("sha256 e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 mismatch");
  keeps(
    "error: /Users/zain/projects/fun/markhor/.claude/worktrees/agent-a083e7d0512ce6a11 is busy",
  );
  keeps("TypeError: Cannot read properties of undefined (reading 'useParsedMarkdownForStream')");
  keeps("push rejected: refs/heads/worktree-agent-a083e7d0512ce6a11 is behind origin");
  keeps("See https://github.com/z/markhor/pull/42 for details.");
  keeps("");
});

const COMMAND_CASES: ReadonlyArray<[string, string]> = [
  ["markhor pair --token 3f9a1c7e5b2d4a60", "3f9a1c7e5b2d4a60"],
  ["login --password hunter2 now", "hunter2"],
  ['login --password "two words" now', "two words"],
  ["run --api-key abc123xyz", "abc123xyz"],
  ["run --api-key=abc123xyz", "abc123xyz"],
  ["curl -H 'Authorization: Bearer abc123xyz789'", "abc123xyz789"],
  ["FOO_TOKEN=abc123xyz run", "abc123xyz"],
  ["open https://h.example/pair#token=abc123xyz", "abc123xyz"],
];

for (const [command, secret] of COMMAND_CASES) {
  test(`command secrets are hidden: ${command}`, () => {
    hides(command, secret);
  });
}

test("flags that only count tokens stay readable", () => {
  keeps("run --max-tokens 100 --verbose");
});
