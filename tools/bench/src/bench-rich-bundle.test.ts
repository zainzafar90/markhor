import assert from "node:assert/strict";
import { test } from "node:test";

import { firstLoadFiles, leakedMarkers, LAZY_MARKERS } from "./bench-rich-bundle.ts";

const HTML = `<!doctype html><html><head>
<script type="module" crossorigin src="/assets/index-AbC123.js"></script>
<link rel="modulepreload" crossorigin href="/assets/suspense-Dfdu7TSr.js">
<link rel="stylesheet" crossorigin href="/assets/index-Zz.css">
<link rel="manifest" href="/manifest.webmanifest">
</head></html>`;

test("the first load is the entry script and its module preloads, nothing else", () => {
  assert.deepEqual(firstLoadFiles(HTML), ["assets/index-AbC123.js", "assets/suspense-Dfdu7TSr.js"]);
});

test("a page with no entry script is an error, so the check cannot pass on an empty list", () => {
  assert.throws(() => firstLoadFiles("<html></html>"), /no entry script/);
});

test("a marker that only lazy code carries is reported when it sits in a first-load file", () => {
  const leaked = leakedMarkers({
    "assets/index-a.js": `x${LAZY_MARKERS[0]}y`,
    "assets/other.js": "clean",
  });

  assert.deepEqual(leaked, [{ file: "assets/index-a.js", marker: LAZY_MARKERS[0] }]);
});

test("clean first-load files report nothing", () => {
  assert.deepEqual(leakedMarkers({ "assets/index-a.js": "clean" }), []);
});
