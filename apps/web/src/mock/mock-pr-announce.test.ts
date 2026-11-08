import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient, QueryObserver } from "@tanstack/react-query";

import { prDetailKey } from "../environments/env-query-keys.ts";
import { invalidatePrUpdate } from "../pull-requests/pane/pr-update-invalidate.ts";
import { createMockApi } from "./mock-api.ts";

const PROJECT = "01920000-0000-7000-8000-000000001001";
const BUSY = 12;
const HEAD = "c".repeat(40);

const settle = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 10));

test("a write announces pr.updated with no conversation and the parts it changed", async () => {
  const api = createMockApi({ stepDelayMs: 0 });
  const heard: unknown[] = [];

  api.server.journal.listeners.add((event) => heard.push(event));
  await api.writePr(PROJECT, {
    number: BUSY,
    head: HEAD,
    write: { kind: "comment", body: "hi" },
  });

  const event = api.server.journal.events.find((each) => each.type === "pr.updated");

  assert.ok(event?.type === "pr.updated");
  assert.equal(event.conversation_id, null);
  assert.equal(event.data.number, BUSY);
  assert.deepEqual(event.data.parts, ["conversation"]);
  assert.equal(heard.length, 1);
});

test("a refused write announces nothing", async () => {
  const api = createMockApi({ stepDelayMs: 0 });

  await api.writePr(PROJECT, {
    number: BUSY,
    head: "f".repeat(40),
    write: { kind: "comment", body: "late" },
  });

  assert.equal(
    api.server.journal.events.some((each) => each.type === "pr.updated"),
    false,
  );
});

test("a forced read announces every part, a plain read nothing", async () => {
  const api = createMockApi({ stepDelayMs: 0 });

  await api.getPrDetail(PROJECT, BUSY, false);
  assert.equal(api.server.journal.events.length, 0);

  await api.getPrDetail(PROJECT, BUSY, true);

  const event = api.server.journal.events[0];

  assert.ok(event?.type === "pr.updated");
  assert.deepEqual(event.data.parts, ["header", "checks", "conversation", "files"]);
});

test("the second device refreshes its open detail when the first device writes", async () => {
  const api = createMockApi({ stepDelayMs: 0 });
  const second = new QueryClient();
  const reads = { count: 0 };
  const observer = new QueryObserver(second, {
    queryKey: prDetailKey("vps", PROJECT, BUSY),
    staleTime: Number.POSITIVE_INFINITY,
    queryFn: () => {
      reads.count += 1;

      return { kind: "ok", detail: { header: { repo: "zain/markhor-site" } } };
    },
  });
  const stop = observer.subscribe(() => undefined);

  await settle();
  api.server.journal.listeners.add((event) => {
    if (event.type === "pr.updated") {
      void invalidatePrUpdate(second, "vps", event.data, true);
    }
  });
  await api.writePr(PROJECT, {
    number: BUSY,
    head: HEAD,
    write: { kind: "comment", body: "hi" },
  });
  await settle();
  stop();

  assert.equal(reads.count, 2);
});
