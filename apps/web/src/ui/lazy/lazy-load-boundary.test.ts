import assert from "node:assert/strict";
import { test } from "node:test";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";

import { LazyLoadBoundary, RetryNotice } from "./lazy-load-boundary.ts";

type Failure = ConstructorParameters<typeof LazyLoadBoundary<object>>[0]["failure"];

function failedBoundary(failure: Failure): LazyLoadBoundary<object> {
  const boundary = new LazyLoadBoundary<object>({
    label: "the test pane",
    props: {},
    failure,
    onRetry: () => undefined,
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
  assert.match(html, /Couldn&#x27;t load/);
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
