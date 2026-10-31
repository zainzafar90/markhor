import assert from "node:assert/strict";
import { test } from "node:test";

import { renderTex } from "./rich-math-engine.ts";

const VALID = [
  "\\frac{a}{b}",
  "x^2_i",
  "\\sqrt[3]{x}",
  "\\sum_{i=0}^{n} i",
  "\\int_0^\\infty e^{-x}dx",
  "\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix}",
  "\\begin{cases} x & y \\\\ z & w \\end{cases}",
  "\\begin{aligned} a &= b \\\\ c &= d \\end{aligned}",
  "\\boxed{x}",
  "\\cancel{x}",
  "\\underbrace{a+b}_{n}",
  "\\hat{x}\\vec{v}\\tilde{y}\\bar{z}\\dot{u}",
  "\\mathbb{R}\\mathcal{L}\\mathscr{F}\\mathfrak{g}",
  "\\text{hello <b> world}",
  "\\color{red}{x}",
  "\\lim_{x\\to 0} f(x)",
  "x'''",
  "\\left( \\frac{a}{b} \\right)",
  "\\binom{n}{k}",
  "\\begin{array}{c|c} a & b \\\\ \\hline c & d \\end{array}",
];

test("common formulas render to a sanitized tree, so the allow-list covers the engine's output", () => {
  for (const tex of VALID) {
    for (const display of [false, true]) {
      const result = renderTex(tex, display);

      assert.equal(result.kind, "ok", `${tex} (display ${display}): ${JSON.stringify(result)}`);
    }
  }
});

test("display mode marks the root block", () => {
  const result = renderTex("x", true);

  assert.ok(result.kind === "ok");
  assert.equal(result.root.attrs["display"], "block");
});

test("a syntax error is an invalid result with a short message, not an exception", () => {
  const result = renderTex("\\frac{", false);

  assert.ok(result.kind === "invalid");
  assert.ok(result.message.length > 0 && result.message.length <= 200);
});

test("link, include, html and macro-loop commands are refused, so TeX cannot reach out", () => {
  for (const tex of [
    "\\href{javascript:alert(1)}{x}",
    "\\url{http://e.co}",
    "\\includegraphics{http://e.co/x.png}",
    "\\htmlClass{md-code}{x}",
    "\\htmlStyle{color:red}{x}",
    "\\htmlId{a}{x}",
    "\\def\\a{\\a\\a}\\a",
  ]) {
    assert.equal(renderTex(tex, false).kind, "invalid", tex);
  }
});

test("a huge rule or space is capped, not drawn at its asked size", () => {
  for (const tex of ["\\rule{1000000em}{1000000em}", "\\hspace{99999pt}x", "\\kern 9999em x"]) {
    const result = renderTex(tex, false);

    assert.ok(result.kind === "ok", tex);
    assert.ok(!JSON.stringify(result.root).match(/\d{4,}(em|pt)/), tex);
  }
});

test("a deeply nested formula is refused fast instead of hanging", () => {
  const started = Date.now();
  const result = renderTex(`${"{".repeat(3_000)}x${"}".repeat(3_000)}`, false);

  assert.ok(result.kind === "ok" || result.kind === "invalid");
  assert.ok(Date.now() - started < 2_000);
});
