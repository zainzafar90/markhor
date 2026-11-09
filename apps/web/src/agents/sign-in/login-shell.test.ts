import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../../api/api-result.ts";
import { createLoginShell } from "./login-shell.ts";

function ok(value: unknown): Promise<ApiResult<never>> {
  return Promise.resolve({
    kind: "ok",
    status: 200,
    value,
  } as unknown as ApiResult<never>);
}

function fakeApi() {
  const closed: string[] = [];
  let opened = 0;
  const api = {
    openLoginTerminal: () => {
      opened += 1;

      return ok({ terminal: { terminal_id: `t${opened}` } });
    },
    sendTerminalInput: () => ok({ applied: true, next_seq: 1 }),
    closeTerminal: (id: string) => {
      closed.push(id);

      return ok({});
    },
  };

  return { api, closed, opens: () => opened };
}

test("a second start reuses the open terminal", async () => {
  const { api, opens } = fakeApi();
  const shell = createLoginShell(api);

  assert.equal((await shell.start("claude login")).kind, "opened");
  assert.equal((await shell.start("claude login")).kind, "ignored");
  assert.equal(opens(), 1);
});

test("a start while one is opening is ignored", async () => {
  const { api, opens } = fakeApi();
  const shell = createLoginShell(api);
  const [first, second] = await Promise.all([shell.start("x"), shell.start("x")]);

  assert.deepEqual([first.kind, second.kind], ["opened", "ignored"]);
  assert.equal(opens(), 1);
});

test("dispose closes the owned terminal", async () => {
  const { api, closed } = fakeApi();
  const shell = createLoginShell(api);

  await shell.start("x");
  shell.dispose();
  assert.deepEqual(closed, ["t1"]);
});

test("dispose while opening closes the terminal once it exists", async () => {
  const { api, closed } = fakeApi();
  const shell = createLoginShell(api);
  const started = shell.start("x");

  shell.dispose();
  assert.equal((await started).kind, "abandoned");
  assert.deepEqual(closed, ["t1"]);
});

test("dispose stops input retries after a connection failure", async () => {
  const { api } = fakeApi();
  let sends = 0;
  const shell = createLoginShell({
    ...api,
    sendTerminalInput: () => {
      sends += 1;

      return Promise.resolve({
        kind: "unknown",
        reason: "offline",
      } as ApiResult<never>);
    },
  });
  const started = shell.start("x");

  await new Promise((resolve) => setTimeout(resolve, 20));
  shell.dispose();
  assert.equal((await started).kind, "abandoned");
  await new Promise((resolve) => setTimeout(resolve, 1_200));
  assert.equal(sends, 1);
});

test("close hands the terminal back once", async () => {
  const { api, closed } = fakeApi();
  const shell = createLoginShell(api);

  await shell.start("x");
  assert.equal(await shell.close(), null);
  assert.equal(await shell.close(), null);
  assert.deepEqual(closed, ["t1"]);
});
