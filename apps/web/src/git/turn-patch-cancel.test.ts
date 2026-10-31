import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient, QueryObserver } from "@tanstack/react-query";

import { createHttpApi } from "../api/http-api.ts";
import type { TurnFile } from "../contract/git/turn-patch-contract.ts";
import { turnPatchQuery, type PatchSession, type PatchSpan } from "./turn-patch-queries.ts";

const tick = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));
const RUN = "01920000-0000-7000-8000-00000000a001";
const TREE = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

const PATCH_BODY = JSON.stringify({
  environment_id: "01920000-0000-7000-8000-00000000e001",
  conversation_id: "01920000-0000-7000-8000-00000000c001",
  path: "a.ts",
  patch: { kind: "text", text: "@@ -1 +1 @@\n-a\n+b\n" },
});

function file(path: string): TurnFile {
  return {
    path,
    old_path: null,
    status: "modified",
    additions: 1,
    deletions: 1,
    binary: false,
    too_large: false,
  };
}

/* a server that never answers until told to; records each request */
function hangingSession(requests: { url: string; signal: AbortSignal | null }[]): PatchSession {
  return {
    environment: { key: "env", label: "Env", current: true },
    reportUnauthorized: () => assert.fail("unexpected 401"),
    api: createHttpApi({
      baseUrl: "http://fake",
      token: () => null,
      fetch: async (input, init) => {
        const signal = init?.signal ?? null;

        requests.push({ url: String(input), signal });

        return new Promise<Response>((_resolve, reject) => {
          signal?.addEventListener(
            "abort",
            () => reject(new DOMException("cancelled", "AbortError")),
            { once: true },
          );
        });
      },
    }),
  };
}

function span(until: PatchSpan["until"]): PatchSpan {
  return { runId: RUN, until, tree: TREE };
}

test("a file scrolled away aborts its patch request instead of letting it finish", async () => {
  const requests: { url: string; signal: AbortSignal | null }[] = [];
  const client = new QueryClient();
  const session = hangingSession(requests);
  const observer = new QueryObserver(
    client,
    turnPatchQuery(session, "chat", span({ kind: "end" }), file("a.ts")),
  );
  const stop = observer.subscribe(() => undefined);

  await tick();
  assert.equal(requests.length, 1);
  assert.equal(requests[0]?.signal?.aborted, false);
  stop();
  await tick();
  assert.equal(requests[0]?.signal?.aborted, true);
});

test("a superseded scope aborts the patch it was reading", async () => {
  const requests: { url: string; signal: AbortSignal | null }[] = [];
  const client = new QueryClient();
  const session = hangingSession(requests);
  const old = new QueryObserver(
    client,
    turnPatchQuery(session, "chat", span({ kind: "now" }), file("a.ts")),
  );
  const stopOld = old.subscribe(() => undefined);

  await tick();

  const next = { ...span({ kind: "now" }), tree: "0".repeat(40) };
  const fresh = new QueryObserver(client, turnPatchQuery(session, "chat", next, file("a.ts")));

  stopOld();

  const stopFresh = fresh.subscribe(() => undefined);

  await tick();
  assert.equal(requests[0]?.signal?.aborted, true);
  assert.equal(requests[1]?.signal?.aborted, false);
  assert.match(requests[1]?.url ?? "", /tree=0{40}/);
  stopFresh();
});

test("a loaded patch is served from the cache when the file comes back into view", async () => {
  let reads = 0;
  const session: PatchSession = {
    ...hangingSession([]),
    api: createHttpApi({
      baseUrl: "http://fake",
      token: () => null,
      fetch: async () => {
        reads += 1;

        return new Response(PATCH_BODY, { headers: { "content-type": "application/json" } });
      },
    }),
  };
  const client = new QueryClient();
  const query = turnPatchQuery(session, "chat", span({ kind: "end" }), file("a.ts"));
  const first = new QueryObserver(client, query);
  const stopFirst = first.subscribe(() => undefined);

  await tick();
  stopFirst();

  const again = new QueryObserver(client, query);
  const stopAgain = again.subscribe(() => undefined);

  await tick();
  assert.equal(reads, 1);
  assert.equal(again.getCurrentResult().data?.kind, "ok");
  stopAgain();
});

test("the patch request names the file, the old path for renames, and the tree only for now", async () => {
  const requests: { url: string; signal: AbortSignal | null }[] = [];
  const client = new QueryClient();
  const session = hangingSession(requests);
  const renamed: TurnFile = { ...file("new name.ts"), old_path: "old.ts", status: "renamed" };
  const now = new QueryObserver(
    client,
    turnPatchQuery(session, "chat", span({ kind: "now" }), renamed),
  );
  const end = new QueryObserver(
    client,
    turnPatchQuery(session, "chat", span({ kind: "end" }), file("a.ts")),
  );
  const stops = [now.subscribe(() => undefined), end.subscribe(() => undefined)];

  await tick();

  const [nowUrl, endUrl] = requests.map((request) => new URL(request.url));

  assert.equal(nowUrl?.searchParams.get("path"), "new name.ts");
  assert.equal(nowUrl?.searchParams.get("old_path"), "old.ts");
  assert.equal(nowUrl?.searchParams.get("tree"), TREE);
  assert.equal(nowUrl?.searchParams.get("to"), "now");
  assert.equal(endUrl?.searchParams.get("tree"), null);
  stops.forEach((stop) => stop());
});
