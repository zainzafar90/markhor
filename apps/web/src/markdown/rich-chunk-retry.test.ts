import assert from "node:assert/strict";
import { test } from "node:test";

import { createElement, type ComponentType, type ReactElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";

import { retryableChunk } from "./rich-chunk-retry.ts";

const Ready: ComponentType<object> = () => createElement("b", null, "loaded");

function render(chunk: ReturnType<typeof retryableChunk<object>>): string {
  const View = chunk.component();
  const element: ReactElement = createElement(View);

  return renderToStaticMarkup(element);
}

const settle = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));

test("a rejected import stays rejected until the chunk is renewed", async () => {
  let calls = 0;
  const chunk = retryableChunk<object>(() => {
    calls += 1;

    return calls === 1 ? Promise.reject(new Error("offline")) : Promise.resolve({ default: Ready });
  });

  assert.throws(() => render(chunk));
  await settle();
  assert.throws(() => render(chunk), /offline/);
  assert.equal(calls, 1);

  chunk.renew();
  assert.throws(() => render(chunk));
  await settle();

  assert.equal(calls, 2);
  assert.equal(render(chunk), "<b>loaded</b>");
});
