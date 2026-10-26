import assert from "node:assert/strict";
import { test } from "node:test";

import { parseMathml } from "./rich-mathml-tree.ts";

function reasonOf(markup: string): string | null {
  const parsed = parseMathml(markup);

  return parsed.kind === "invalid" ? parsed.reason : null;
}

test("a fraction parses into nested nodes with decoded text", () => {
  const parsed = parseMathml("<math><mrow><mfrac><mi>a</mi><mn>1</mn></mfrac></mrow></math>");

  assert.deepEqual(parsed, {
    kind: "ok",
    root: {
      tag: "math",
      attrs: {},
      style: {},
      children: [
        {
          tag: "mrow",
          attrs: {},
          style: {},
          children: [
            {
              tag: "mfrac",
              attrs: {},
              style: {},
              children: [
                { tag: "mi", attrs: {}, style: {}, children: ["a"] },
                { tag: "mn", attrs: {}, style: {}, children: ["1"] },
              ],
            },
          ],
        },
      ],
    },
  });
});

test("entities decode to text, never to markup, so '&lt;b&gt;' stays literal text", () => {
  const parsed = parseMathml("<math><mtext>&lt;b&gt; &amp; &#x41;&#66;</mtext></math>");

  assert.ok(parsed.kind === "ok");
  assert.deepEqual(parsed.root.children[0], {
    tag: "mtext",
    attrs: {},
    style: {},
    children: ["<b> & AB"],
  });
});

test("tags outside the MathML allow-list make the formula invalid, so nothing else can render", () => {
  for (const markup of [
    "<math><script>alert(1)</script></math>",
    '<math><a href="javascript:alert(1)">x</a></math>',
    '<math><img src="x"></math>',
    "<math><foreignObject>x</foreignObject></math>",
    "<math><annotation-xml>x</annotation-xml></math>",
    "<math><mglyph/></math>",
    "<math><style>*{}</style></math>",
    "<svg><mi>x</mi></svg>",
  ]) {
    assert.ok(reasonOf(markup) !== null, markup);
  }
});

test("comments, CDATA, doctypes and unknown entities are refused", () => {
  for (const markup of [
    "<math><!-- x --></math>",
    "<math><![CDATA[x]]></math>",
    "<!DOCTYPE math><math/>",
    "<math><mi>&nbsp;</mi></math>",
    "<math><mi>x</math>",
    "<math><mi>x</mi>",
    "<math><mi",
  ]) {
    assert.ok(reasonOf(markup) !== null, markup);
  }
});

test("event handlers, links and ids never survive, so a node cannot run or navigate", () => {
  const parsed = parseMathml(
    '<math onload="x()"><mi onclick="x()" href="http://e.co" id="a" xlink:href="x" mathvariant="normal">a</mi></math>',
  );

  assert.ok(parsed.kind === "ok");
  assert.deepEqual(parsed.root.attrs, {});
  assert.deepEqual(parsed.root.children[0], {
    tag: "mi",
    attrs: { mathvariant: "normal" },
    style: {},
    children: ["a"],
  });
});

test("styles keep layout declarations only, so no url, import or position can load", () => {
  const parsed = parseMathml(
    '<math><mi style="padding-left:5.5pt;background-image:url(http://e.co/x);color:#ff0000;color:undefined;position:fixed;width:expression(1)">a</mi></math>',
  );

  assert.ok(parsed.kind === "ok");
  assert.deepEqual(parsed.root.children[0], {
    tag: "mi",
    attrs: {},
    style: { paddingLeft: "5.5pt", color: "#ff0000" },
    children: ["a"],
  });
});

test("only the engine's own class names survive, so a formula cannot borrow app styles", () => {
  const parsed = parseMathml('<math><mi class="tml-sml-pad md-code mathscr">a</mi></math>');

  assert.ok(parsed.kind === "ok");
  assert.deepEqual(parsed.root.children[0], {
    tag: "mi",
    attrs: { class: "tml-sml-pad mathscr" },
    style: {},
    children: ["a"],
  });
});

test("a span from the engine's equation tag is allowed around the math", () => {
  const parsed = parseMathml(
    '<span class="tml-eqn"><math><mi>a</mi></math><span class="tml-tag">(1)</span></span>',
  );

  assert.equal(parsed.kind, "ok");
});

test("a formula nested too deep or too large is refused, so it cannot hang the page", () => {
  const deep = `${"<mrow>".repeat(80)}<mi>a</mi>${"</mrow>".repeat(80)}`;
  const wide = `<math>${"<mi>a</mi>".repeat(6_000)}</math>`;

  assert.ok(reasonOf(`<math>${deep}</math>`) !== null);
  assert.ok(reasonOf(wide) !== null);
});
