import assert from "node:assert/strict";
import { test } from "node:test";

import { routedFetch, type RouteBook } from "./routed-fetch.ts";

const A = "http://a:1";
const B = "http://b:1";

function setup(reachable: readonly string[], routes: readonly string[] = [A, B]) {
  const calls: string[] = [];
  const used: string[] = [];
  const book: RouteBook = {
    primary: A,
    routes: () => routes,
    last: () => used.at(-1),
    used: (origin) => used.push(origin),
  };
  const inner = ((input: string) => {
    calls.push(input);

    return reachable.some((origin) => input.startsWith(origin))
      ? Promise.resolve(new Response("{}", { status: 401 }))
      : Promise.reject(new TypeError("fetch failed"));
  }) as unknown as typeof fetch;

  return { fetch: routedFetch(book, inner), calls, used };
}

test("a refused first address falls through to the next, once each", async () => {
  const run = setup([B]);
  const response = await run.fetch(`${A}/v1/events`);

  assert.equal(response.status, 401);
  assert.deepEqual(run.calls, [`${A}/v1/events`, `${B}/v1/events`]);
  assert.deepEqual(run.used, [B]);
});

test("the next request starts at the address that worked", async () => {
  const run = setup([B]);

  await run.fetch(`${A}/v1/one`);
  run.calls.length = 0;
  await run.fetch(`${A}/v1/two`);

  assert.deepEqual(run.calls, [`${B}/v1/two`]);
});

test("when every address fails the last error comes back after one pass", async () => {
  const run = setup([]);

  await assert.rejects(run.fetch(`${A}/v1/x`), TypeError);
  assert.equal(run.calls.length, 2);
  assert.deepEqual(run.used, []);
});

test("a caller abort stops at once instead of trying more addresses", async () => {
  const run = setup([]);
  const controller = new AbortController();

  controller.abort();
  await assert.rejects(run.fetch(`${A}/v1/x`, { signal: controller.signal }));
  assert.equal(run.calls.length, 1);
});

test("a timeout moves the next attempt to the other address", async () => {
  const run = setup([B]);
  const signal = AbortSignal.timeout(1);

  await new Promise((resolve) => setTimeout(resolve, 10));
  await assert.rejects(run.fetch(`${A}/v1/x`, { signal }));
  run.calls.length = 0;
  await run.fetch(`${A}/v1/y`);

  assert.deepEqual(run.calls, [`${B}/v1/y`]);
});

test("a request to another origin is passed through untouched", async () => {
  const run = setup([]);

  await assert.rejects(run.fetch("http://other:9/v1/x"));
  assert.deepEqual(run.calls, ["http://other:9/v1/x"]);
});

test("a failed write is not replayed; the next request starts elsewhere", async () => {
  const run = setup([B]);

  await assert.rejects(run.fetch(`${A}/v1/send`, { method: "POST" }));
  assert.deepEqual(run.calls, [`${A}/v1/send`]);

  run.calls.length = 0;
  await run.fetch(`${A}/v1/send`, { method: "POST" });
  assert.deepEqual(run.calls, [`${B}/v1/send`]);
});

test("a body that fails after headers moves the next request elsewhere", async () => {
  const calls: string[] = [];
  const used: string[] = [];
  const book: RouteBook = {
    primary: A,
    routes: () => [A, B],
    last: () => used.at(-1),
    used: (origin) => used.push(origin),
  };
  const inner = ((input: string) => {
    calls.push(input);

    const body = input.startsWith(A)
      ? new ReadableStream({
          start(controller) {
            controller.error(new TypeError("body stalled"));
          },
        })
      : "{}";

    return Promise.resolve(new Response(body, { status: 200 }));
  }) as unknown as typeof fetch;
  const routed = routedFetch(book, inner);

  await assert.rejects((await routed(`${A}/v1/one`)).text(), TypeError);
  calls.length = 0;
  assert.equal(await (await routed(`${A}/v1/two`)).text(), "{}");
  assert.deepEqual(calls, [`${B}/v1/two`]);
});

test("a wrapped response keeps its url and redirected flag", async () => {
  const book: RouteBook = { primary: A, routes: () => [A], last: () => undefined, used: () => {} };
  const inner = (() => {
    const response = new Response("{}", { status: 200 });

    Object.defineProperty(response, "url", { value: `${A}/final` });
    Object.defineProperty(response, "redirected", { value: true });

    return Promise.resolve(response);
  }) as unknown as typeof fetch;
  const response = await routedFetch(book, inner)(`${A}/v1/one`);

  assert.equal(response.url, `${A}/final`);
  assert.equal(response.redirected, true);
});
