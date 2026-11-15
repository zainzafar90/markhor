import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";

import { PLAY_SANDBOX, STILL_SANDBOX } from "./page-sandbox.ts";

const FORBIDDEN = [
  "allow-same-origin",
  "allow-top-navigation",
  "allow-top-navigation-by-user-activation",
  "allow-popups",
  "allow-popups-to-escape-sandbox",
  "allow-downloads",
];

test("the play sandbox carries none of the dangerous tokens", () => {
  const tokens = PLAY_SANDBOX.split(" ");

  for (const word of FORBIDDEN) {
    assert.equal(tokens.includes(word), false, word);
  }

  assert.deepEqual(tokens.toSorted(), [
    "allow-forms",
    "allow-modals",
    "allow-pointer-lock",
    "allow-scripts",
  ]);
});

test("the still sandbox is the empty string", () => {
  assert.equal(STILL_SANDBOX, "");
});

test("frame files take the sandbox from the constants and never listen for messages", () => {
  for (const name of ["page-frame.tsx", "../agent-show/page/show-page-still.tsx"]) {
    const source = readFileSync(new URL(name, import.meta.url), "utf8");

    assert.equal(/sandbox="/.test(source), false, `${name} hard-codes a sandbox`);
    assert.equal(/allow-(same-origin|top-navigation|popups|downloads)/.test(source), false);
    assert.equal(source.includes('"message"'), false, `${name} listens for messages`);
  }
});

test("canvas frames reuse the same frame components and add no sandbox of their own", () => {
  const dir = new URL("../agent-canvas/", import.meta.url);
  const files = readdirSync(dir, { recursive: true, encoding: "utf8" }).filter((name) =>
    /\.(ts|tsx)$/.test(name),
  );
  const tile = readFileSync(new URL("tile/canvas-page-tile.tsx", dir), "utf8");

  assert.ok(files.length > 0);
  assert.ok(tile.includes("page-frame.tsx") && tile.includes("show-page-still.tsx"));

  for (const name of files.filter((file) => !file.endsWith(".test.ts"))) {
    const source = readFileSync(new URL(name, dir), "utf8");

    assert.equal(/sandbox=|<iframe/.test(source), false, `${name} builds its own frame`);
    assert.equal(/allow-(same-origin|top-navigation|popups|downloads)/.test(source), false);
    assert.equal(source.includes('"message"'), false, `${name} listens for messages`);
  }
});

test("the diagram bridge ignores messages from any other frame", () => {
  const source = readFileSync(
    new URL("../markdown/diagram/rich-diagram-iframe.ts", import.meta.url),
    "utf8",
  );

  assert.ok(source.includes("event.source !== frame.contentWindow"));
});
