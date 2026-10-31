import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/markhor-api.ts";
import type { TerminalInput, TerminalInputReply } from "../contract/workspace/terminal-contract.ts";
import { decodeBase64 } from "./terminal-base64.ts";
import { createInputPump } from "./terminal-input-pump.ts";

const ENV = "01920000-0000-7000-8000-00000000e001";

function applied(next: number): ApiResult<TerminalInputReply> {
  return { kind: "ok", status: 200, value: { environment_id: ENV, applied: true, next_seq: next } };
}

const lost: ApiResult<TerminalInputReply> = { kind: "unknown", reason: "network error" };

const text = (body: TerminalInput): string => new TextDecoder().decode(decodeBase64(body.data));

function setup(results: ApiResult<TerminalInputReply>[]) {
  const sent: TerminalInput[] = [];
  const failures: string[] = [];
  const queue = [...results];
  const pump = createInputPump({
    clientId: "c1",
    send: (body) => {
      sent.push(body);

      return Promise.resolve(queue.shift() ?? applied(body.seq + 1));
    },
    sleep: () => Promise.resolve(),
    onRefused: (message) => failures.push(message),
  });

  return { pump, sent, failures };
}

test("typed text is sent once per write, numbered in order", async () => {
  const { pump, sent } = setup([]);

  pump.write(new TextEncoder().encode("a"));
  pump.write(new TextEncoder().encode("b"));
  await pump.idle();

  assert.deepEqual(
    sent.map((body) => [body.seq, text(body)]),
    [
      [0, "a"],
      [1, "b"],
    ],
  );
});

test("a lost reply retries the same number so the server types it once", async () => {
  const { pump, sent } = setup([lost, lost]);

  pump.write(new TextEncoder().encode("x"));
  await pump.idle();

  assert.deepEqual(
    sent.map((body) => body.seq),
    [0, 0, 0],
  );
});

test("a 403 stops the pump and says why instead of retrying forever", async () => {
  const forbidden: ApiResult<TerminalInputReply> = {
    kind: "rejected",
    status: 403,
    retryAfterMs: null,
    error: { environment_id: ENV, error: "terminal_off", message: "off" },
  };
  const { pump, sent, failures } = setup([forbidden]);

  pump.write(new TextEncoder().encode("x"));
  await pump.idle();

  assert.equal(sent.length, 1);
  assert.deepEqual(failures, ["off"]);
});

test("input past the queue cap is refused out loud", async () => {
  const { pump, failures } = setup([]);

  pump.write(new Uint8Array(300 * 1024));
  await pump.idle();

  assert.match(failures[0] ?? "", /too much input/i);
});

function remount(terminalId: string, sent: TerminalInput[]) {
  return createInputPump({
    terminalId,
    send: (body) => {
      sent.push(body);

      return Promise.resolve(applied(body.seq + 1));
    },
    sleep: () => Promise.resolve(),
    onRefused: () => undefined,
  });
}

test("a remount of the same terminal keeps its client id and numbering", async () => {
  const sent: TerminalInput[] = [];
  const first = remount("t-resume", sent);

  first.write(new TextEncoder().encode("a"));
  await first.idle();
  first.dispose();

  const second = remount("t-resume", sent);

  second.write(new TextEncoder().encode("b"));
  await second.idle();

  assert.equal(sent[1]?.client_id, sent[0]?.client_id);
  assert.deepEqual(
    sent.map((body) => body.seq),
    [0, 1],
  );
});

test("two mounts of one terminal never share a client id", async () => {
  const sent: TerminalInput[] = [];
  const first = remount("t-split", sent);

  first.write(new TextEncoder().encode("a"));
  await first.idle();
  first.dispose();

  const second = remount("t-split", sent);
  const third = remount("t-split", sent);

  second.write(new TextEncoder().encode("b"));
  third.write(new TextEncoder().encode("c"));
  await Promise.all([second.idle(), third.idle()]);

  assert.notEqual(sent[1]?.client_id, sent[2]?.client_id);
});

test("a remount after unsent input starts a fresh client id", async () => {
  const sent: TerminalInput[] = [];
  const stuck = createInputPump({
    terminalId: "t-pending",
    send: (body) => {
      sent.push(body);

      return Promise.resolve(lost);
    },
    sleep: () => Promise.reject(new Error("stop")),
    onRefused: () => undefined,
  });

  stuck.write(new TextEncoder().encode("a"));
  await stuck.idle().catch(() => undefined);
  stuck.dispose();

  const next = remount("t-pending", sent);

  next.write(new TextEncoder().encode("b"));
  await next.idle();

  assert.notEqual(sent.at(-1)?.client_id, sent[0]?.client_id);
  assert.equal(sent.at(-1)?.seq, 0);
});
