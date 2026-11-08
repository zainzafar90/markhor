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

test("a credential inside a JSON string is hidden, text around it stays", () => {
  hides(
    '{"response":"{\\"password\\":\\"hunter2\\"}"}',
    "hunter2",
    '{"response":"{\\"password\\":\\"[hidden]\\"}"}',
  );
});

test("a credential is hidden at every escape depth", () => {
  let wrapped = JSON.stringify({ password: "hunter2", user: "zain" });

  for (let depth = 1; depth <= 4; depth += 1) {
    wrapped = JSON.stringify({ response: wrapped });
    const shown = withoutSecrets(wrapped);

    assert.ok(!shown.includes("hunter2"), `depth ${depth}: ${shown}`);
    assert.ok(shown.includes("zain"), `depth ${depth}: ${shown}`);
    assert.ok(shown.includes("[hidden]"), `depth ${depth}: ${shown}`);
  }
});

test("an escaped quote inside a nested credential does not end it early", () => {
  const inner = JSON.stringify({ password: 'ab"cd', user: "zain" });
  const shown = withoutSecrets(JSON.stringify({ response: inner }));

  assert.ok(!shown.includes("cd"), shown);
  assert.ok(shown.includes("zain"), shown);
});

test("an unquoted nested credential is hidden", () => {
  hides('{"response":"{\\"password\\":123456}"}', "123456");
  hides('{"response":"{\\"api_key\\": \\"k-1-2\\", \\"id\\": 7}"}', "k-1-2");
});

test("nested fields that are not credentials stay readable", () => {
  const raw = '{"response":"{\\"user\\":\\"zain\\",\\"max_tokens\\":9}"}';

  assert.equal(withoutSecrets(raw), raw);
});

test("a flag with an unclosed quote does not hide a later credential flag", () => {
  hides('--note "prefix --password hunter2', "hunter2", '--note "prefix --password [hidden]');
  hides("run --label 'a b --token abc123xyz now", "abc123xyz");
});

test("an escaped quote inside a credential flag value does not end it", () => {
  hides('login --password "abc\\"def" now', "def", "login --password [hidden] now");
  hides('login --password "abc\\"def', "def", "login --password [hidden]");
  hides("login --password 'it\\'s' now", "s'", "login --password [hidden] now");
});

test("an escaped quote inside a quoted credential does not end it", () => {
  hides('password="abc\\"def" next', "def", 'password="[hidden]" next');
  hides("token='it\\'s secret' next", "secret", "token='[hidden]' next");
  hides('{"password":"ab\\"cd","user":"zain"}', "cd", '{"password":"[hidden]","user":"zain"}');
  hides('password="abc\\"def', "def");
});

test("a credential list or object is hidden whole", () => {
  hides('{"out":"{\\"passwords\\":[\\"hunter2\\"]}"}', "hunter2");
  hides('{"passwords":["hunter2","other"]}', "hunter2");
  hides('{"credentials":{"user":"hunter2"}}', "hunter2");
});

test("an escaped space stays inside a flag's value", () => {
  hides("--password alpha\\ bravo tail", "bravo", "--password [hidden] tail");
});

test("nested brackets do not end a credential container early", () => {
  hides(
    '{"credentials":{"a":["x"],"b":"hunter2"},"id":7}',
    "hunter2",
    '{"credentials":[hidden],"id":7}',
  );
  hides('{"secrets":["]","hunter2"],"id":7}', "hunter2", '{"secrets":[hidden],"id":7}');
});

test("a credential container over several lines is hidden whole", () => {
  hides(
    '"credentials": {\n  "user": "zain",\n  "pass": "hunter2"\n}\nafter',
    "hunter2",
    '"credentials": [hidden]\nafter',
  );
});

test("an unclosed credential container hides to the end", () => {
  hides('{"secrets":["hunter2","other', "other");
});

test("adjacent quoted flag fragments are one value", () => {
  hides('login --password "a""b" now', "b", "login --password [hidden] now");
});
