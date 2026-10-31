import assert from "node:assert/strict";
import { test } from "node:test";

import {
  checkSvg,
  diagramLimitReason,
  MAX_DIAGRAM_BYTES,
  MAX_DIAGRAM_LINES,
  MAX_SVG_CHARS,
  svgDataUrl,
} from "./rich-diagram-guard.ts";

const SVG =
  '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 80"><g><text>A</text></g></svg>';

test("a small diagram source is inside the limits", () => {
  assert.equal(diagramLimitReason("graph TD\n  A-->B"), null);
});

test("a 20 KiB source is refused with a reason before any engine sees it", () => {
  const reason = diagramLimitReason(`graph TD\n${"A-->B\n".repeat(4_000)}`);

  assert.ok(reason !== null && reason.includes("too large"));
  assert.ok(MAX_DIAGRAM_BYTES === 16 * 1024);
});

test("more than 256 lines is refused even when each line is short", () => {
  const reason = diagramLimitReason("A\n".repeat(MAX_DIAGRAM_LINES + 1));

  assert.ok(reason !== null && reason.includes("lines"));
});

test("multi-byte text counts as bytes, so emoji cannot slip past the size limit", () => {
  assert.ok(diagramLimitReason("😀".repeat(5_000)) !== null);
});

test("plain svg passes and reports its natural width from the viewBox", () => {
  assert.deepEqual(checkSvg(SVG), { kind: "safe", width: 120 });
});

test("a width attribute is used when there is no viewBox", () => {
  assert.deepEqual(checkSvg('<svg width="300.5px" height="10"></svg>'), {
    kind: "safe",
    width: 300.5,
  });
});

test("svg with script, handlers, outside references or imports is refused, though an image would not run them", () => {
  for (const svg of [
    "<svg><script>alert(1)</script></svg>",
    '<svg onload="alert(1)"></svg>',
    '<svg><rect onclick = "x()"/></svg>',
    '<svg><image href="https://evil.example/p.png"/></svg>',
    '<svg><image xlink:href="//evil.example/p.png"/></svg>',
    "<svg><style>@import url(https://evil.example/a.css);</style></svg>",
    '<svg><rect style="fill:url(https://evil.example/x)"/></svg>',
    '<svg><a href="https://evil.example"><text>x</text></a></svg>',
  ]) {
    assert.equal(checkSvg(svg).kind, "unsafe", svg);
  }
});

test("local fragment references and inline images are fine", () => {
  const svg =
    '<svg><defs><marker id="m"/></defs><path marker-end="url(#m)"/><image href="data:image/png;base64,AAAA"/></svg>';

  assert.equal(checkSvg(svg).kind, "safe");
});

test("output over 2 MiB and non-svg output are refused", () => {
  assert.equal(checkSvg(`<svg>${"x".repeat(MAX_SVG_CHARS)}</svg>`).kind, "unsafe");
  assert.equal(checkSvg("<div>no</div>").kind, "unsafe");
  assert.equal(checkSvg("").kind, "unsafe");
});

test("the picture's data URL round-trips the svg exactly, so nothing is altered on the way to the image", () => {
  const url = svgDataUrl(SVG);

  assert.ok(url.startsWith("data:image/svg+xml;charset=utf-8,"));
  assert.equal(decodeURIComponent(url.slice(url.indexOf(",") + 1)), SVG);
});

test("SVG output counts UTF-8 bytes, including multibyte labels", () => {
  const svg = `<svg><text>${"😀".repeat(MAX_SVG_CHARS / 4)}</text></svg>`;

  assert.ok(svg.length < MAX_SVG_CHARS);
  assert.equal(checkSvg(svg).kind, "unsafe");
});
