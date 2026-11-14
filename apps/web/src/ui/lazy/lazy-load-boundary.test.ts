import assert from "node:assert/strict";
import { test } from "node:test";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";

import { LazyLoadBoundary, RetryNotice } from "./lazy-load-boundary.ts";
import { lazyWarm } from "./lazy-warm.ts";

type Failure = ConstructorParameters<typeof LazyLoadBoundary<object>>[0]["failure"];

function failedBoundary(failure: Failure): LazyLoadBoundary<object> {
  const boundary = new LazyLoadBoundary<object>({
    label: "the test pane",
    props: {},
    failure,
    onRetry: () => undefined,
    retries: 0,
    children: null,
  });

  boundary.state = LazyLoadBoundary.getDerivedStateFromError();

  return boundary;
}

function rootWith(boundary: LazyLoadBoundary<object>): string {
  return renderToStaticMarkup(createElement("main", null, "app root", boundary.render()));
}

test("a rejected chunk leaves the root rendering with a retry", () => {
  const html = rootWith(failedBoundary(RetryNotice));

  assert.match(html, /app root/);
  assert.match(html, /Could not load this/);
  assert.match(html, />Retry</);
});

test("a quiet failure shows nothing and the root stays", () => {
  assert.equal(rootWith(failedBoundary(null)), "<main>app root</main>");
});

test("the failure is logged with the feature's name", () => {
  const warn = console.warn;
  const seen: unknown[][] = [];

  console.warn = (...args: unknown[]) => void seen.push(args);

  try {
    failedBoundary(null).componentDidCatch(new Error("Failed to fetch"));
  } finally {
    console.warn = warn;
  }

  assert.match(String(seen[0]?.[0]), /the test pane failed to load/);
});

test("after one failed Retry the notice offers Reload, since the page cached the failure", () => {
  const html = renderToStaticMarkup(createElement(RetryNotice, { onRetry: () => {}, retries: 1 }));

  assert.match(html, />Reload</);
  assert.doesNotMatch(html, />Retry</);
});

function Done(): null {
  return null;
}

test("a failing import is retried and then loads", async () => {
  let calls = 0;
  const warm = lazyWarm<object>(
    async () => {
      calls += 1;

      if (calls === 1) {
        throw new TypeError("Failed to fetch dynamically imported module: x");
      }

      return Done;
    },
    { label: "the test pane" },
  );

  await assert.rejects(warm.load(), /Failed to fetch/);
  assert.equal((await warm.load()).default, Done);
  assert.equal(calls, 2);
});
