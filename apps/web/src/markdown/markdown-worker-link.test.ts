import assert from "node:assert/strict";
import { test } from "node:test";

import { answerParseRequest, type ParseInput, type ParseRequest } from "./markdown-protocol.ts";
import {
  createWorkerLink,
  type ParseOutcome,
  type WorkerHandlers,
  type WorkerLinkOptions,
} from "./markdown-worker-link.ts";

type FakeWorker = {
  handlers: WorkerHandlers;
  posted: ParseRequest[];
  terminated: boolean;
  reply(): void;
};

function fakeSpawn(): { spawn: WorkerLinkOptions["spawn"]; workers: FakeWorker[] } {
  const workers: FakeWorker[] = [];

  return {
    workers,
    spawn(handlers) {
      const worker: FakeWorker = {
        handlers,
        posted: [],
        terminated: false,
        reply() {
          const request = worker.posted.shift();

          if (request) {
            handlers.onResponse(answerParseRequest(request));
          }
        },
      };

      workers.push(worker);

      return {
        post: (request) => worker.posted.push(request),
        terminate: () => {
          worker.terminated = true;
        },
      };
    },
  };
}

function link(
  spawn: WorkerLinkOptions["spawn"],
  issues: string[] = [],
): ReturnType<typeof createWorkerLink> {
  return createWorkerLink({
    spawn,
    timeoutMs: 1_000,
    maxAttempts: 2,
    onIssue: (message) => issues.push(message),
  });
}

function streamed(text: string): ParseInput {
  return { text, streaming: true };
}

test("ids match responses to requests", () => {
  const { spawn, workers } = fakeSpawn();
  const outcomes: string[] = [];
  const client = link(spawn);

  client.parse(streamed("# one"), (outcome) => outcomes.push(`one:${outcome.kind}`));
  client.parse(streamed("two"), (outcome) => outcomes.push(`two:${outcome.kind}`));
  workers[0]?.reply();
  workers[0]?.reply();

  assert.deepEqual(outcomes, ["one:parsed", "two:parsed"]);
  assert.deepEqual(workers[0]?.posted.length, 0);
});

test("a crashed worker restarts and the request is sent again", () => {
  const { spawn, workers } = fakeSpawn();
  const issues: string[] = [];
  const outcomes: ParseOutcome[] = [];
  const client = link(spawn, issues);

  client.parse(streamed("hello"), (outcome) => outcomes.push(outcome));
  workers[0]?.handlers.onCrash("out of memory");

  assert.equal(workers[0]?.terminated, true);
  assert.equal(workers.length, 2);
  assert.deepEqual(
    workers[1]?.posted.map((request) => request.text),
    ["hello"],
  );

  workers[1]?.reply();
  assert.equal(outcomes[0]?.kind, "parsed");
  assert.equal(client.restarts(), 1);
  assert.match(issues[0] ?? "", /restarted: out of memory/);
});

test("late messages from a dead worker are ignored", () => {
  const { spawn, workers } = fakeSpawn();
  const outcomes: ParseOutcome[] = [];
  const client = link(spawn);

  client.parse(streamed("hello"), (outcome) => outcomes.push(outcome));

  const dead = workers[0];

  dead?.handlers.onCrash("gone");
  dead?.handlers.onResponse(answerParseRequest({ id: 1, text: "stale", streaming: true }));
  dead?.handlers.onCrash("gone again");

  assert.equal(outcomes.length, 0);
  assert.equal(client.restarts(), 1);
});

test("a request that keeps crashing the worker fails instead of looping", () => {
  const { spawn, workers } = fakeSpawn();
  const outcomes: ParseOutcome[] = [];
  const client = link(spawn);

  client.parse(streamed("poison"), (outcome) => outcomes.push(outcome));
  workers[0]?.handlers.onCrash("crash 1");
  workers[1]?.handlers.onCrash("crash 2");

  assert.equal(outcomes[0]?.kind, "failed");
  assert.equal(workers.length, 2, "no worker is spawned for nothing");

  client.parse(streamed("fine"), (outcome) => outcomes.push(outcome));
  workers[2]?.reply();
  assert.equal(outcomes[1]?.kind, "parsed");
});

test("a hung worker is restarted after the timeout", (context) => {
  context.mock.timers.enable({ apis: ["setTimeout"] });

  const { spawn, workers } = fakeSpawn();
  const outcomes: ParseOutcome[] = [];
  const client = link(spawn);

  client.parse(streamed("slow"), (outcome) => outcomes.push(outcome));
  context.mock.timers.tick(1_000);

  assert.equal(workers[0]?.terminated, true);
  workers[1]?.reply();
  assert.equal(outcomes[0]?.kind, "parsed");
});
