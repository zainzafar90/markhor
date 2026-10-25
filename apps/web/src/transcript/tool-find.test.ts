import assert from "node:assert/strict";
import { test } from "node:test";

import { createElement, useState } from "react";
import { renderToStaticMarkup } from "react-dom/server";

import { useToolFindExpansion } from "./use-tool-find-expansion.ts";

function ToolBody(props: { stepped: number; leave: boolean }) {
  const [stepped, setStepped] = useState(props.stepped);
  const [open] = useToolFindExpansion(stepped);

  if (props.leave && stepped !== 0 && open) {
    setStepped(0);
  }

  return createElement("button", { "aria-expanded": open }, open ? "queue output" : null);
}

test("a tool mounted after a find step exposes its matched body immediately", () => {
  const markup = renderToStaticMarkup(createElement(ToolBody, { stepped: 1, leave: false }));

  assert.equal(markup, '<button aria-expanded="true">queue output</button>');
});

test("stepping away preserves the tool expansion opened by find", () => {
  const markup = renderToStaticMarkup(createElement(ToolBody, { stepped: 1, leave: true }));

  assert.equal(markup, '<button aria-expanded="true">queue output</button>');
});

test("mounting without a find target keeps the tool collapsed", () => {
  const markup = renderToStaticMarkup(createElement(ToolBody, { stepped: 0, leave: false }));

  assert.equal(markup, '<button aria-expanded="false"></button>');
});
