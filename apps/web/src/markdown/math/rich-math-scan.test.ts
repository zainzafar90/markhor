import assert from "node:assert/strict";
import { test } from "node:test";

import { restoreMath, scanMath, splitMathMarks } from "./rich-math-scan.ts";

const OFF = { singleDollar: false };

const ON = { singleDollar: true };

function texOf(source: string, options = OFF): string[] {
  return scanMath(source, options).spans.map((span) => span.tex);
}

test("double-dollar, bracket and paren forms are math, so agents' common delimiters render", () => {
  assert.deepEqual(texOf("a $$x^2$$ b \\[y\\] c \\(z\\) d"), ["x^2", "y", "z"]);
});

test("single-dollar math is off by default, so '$5 to $10' stays prose", () => {
  assert.deepEqual(texOf("costs $5 to $10 or $x$ more"), []);
});

test("single-dollar math turns on with the setting", () => {
  assert.deepEqual(texOf("so $x+1$ here", ON), ["x+1"]);
});

test("single-dollar prices stay prose even with the setting on, so money is never typeset", () => {
  assert.deepEqual(texOf("from $5 to $10, then $20", ON), []);
});

test("an unclosed formula stays source, so a streaming reply never flashes half math", () => {
  const scanned = scanMath("see $$x^2 + ", OFF);

  assert.deepEqual(scanned.spans, []);
  assert.equal(scanned.text, "see $$x^2 + ");
});

test("math inside code fences and code spans is left alone, so code samples stay code", () => {
  const source = "`$$a$$` and\n\n```\n$$b$$\n\\(c\\)\n```\n\n~~~tex\n$$d$$\n~~~\n$$e$$";

  assert.deepEqual(texOf(source), ["e"]);
});

test("an unclosed code fence hides the rest of the reply from the scan", () => {
  assert.deepEqual(texOf("```\n$$a$$"), []);
});

test("an escaped dollar does not open math", () => {
  assert.deepEqual(texOf("\\$$x$$ and \\\\(not)"), []);
});

test("a blank line ends the search for a closer, so one stray opener cannot swallow the reply", () => {
  assert.deepEqual(texOf("$$ one\n\ntwo $$"), []);
});

test("display math may span lines", () => {
  const scanned = scanMath("$$\n\\int_0^1 x\\,dx\n$$", OFF);

  assert.equal(scanned.spans[0]?.display, true);
  assert.equal(scanned.spans[0]?.tex, "\\int_0^1 x\\,dx");
});

test("inline paren math is not display", () => {
  assert.equal(scanMath("\\(x\\)", OFF).spans[0]?.display, false);
});

test("a formula over the size cap stays source, so one reply cannot hand the engine megabytes", () => {
  assert.deepEqual(texOf(`$$${"x".repeat(20_000)}$$`), []);
});

test("empty math stays source", () => {
  assert.deepEqual(texOf("$$   $$ and \\(\\)"), []);
});

test("the private marker characters in agent text cannot forge a formula", () => {
  const scanned = scanMath("0", OFF);

  assert.deepEqual(scanned.spans, []);
  assert.ok(!scanned.text.includes(""));
});

test("marks split text into formulas and prose", () => {
  const scanned = scanMath("a $$x$$ b \\(y\\) c", OFF);

  assert.deepEqual(splitMathMarks(scanned.text, scanned.spans), [
    "a ",
    scanned.spans[0],
    " b ",
    scanned.spans[1],
    " c",
  ]);
});

test("restoring marks gives back the exact source, so code nodes never show a marker", () => {
  const source = "a $$x$$ b \\(y\\)";
  const scanned = scanMath(source, OFF);

  assert.equal(restoreMath(scanned.text, scanned.spans), source);
});
