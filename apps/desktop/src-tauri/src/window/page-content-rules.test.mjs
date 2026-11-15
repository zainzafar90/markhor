import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const rules = JSON.parse(readFileSync(new URL("page-content-rules.json", import.meta.url), "utf8"));
const SERVER = "http://127.0.0.1:7420";
const ID = "0123456789abcdef0123456789abcdef";
const PAGE = `${SERVER}/page/${ID}`;
const CONTENT = `${PAGE}/content?t=fedcba9876543210fedcba9876543210`;

const matches = (pattern, text) => new RegExp(pattern).test(text);

/* last matching rule decides, as in WebKit */
function allowed(load) {
  let allow = true;

  for (const { trigger, action } of rules) {
    const frame = trigger["if-frame-url"]?.some((pattern) => matches(pattern, load.frame)) ?? true;
    const typed = trigger["resource-type"]?.includes(load.type) ?? true;
    const party = trigger["load-type"]?.includes(load.party ?? "third-party") ?? true;

    if (frame && typed && party && matches(trigger["url-filter"], load.url)) {
      allow = action.type === "ignore-previous-rules";
    }
  }

  return allow;
}

test("the shell and other frames are untouched", () => {
  for (const frame of [`${SERVER}/`, `${SERVER}/index.html`, "http://127.0.0.1:5173/page/beef"]) {
    for (const type of ["script", "fetch", "image", "other", "document"]) {
      assert.ok(allowed({ frame, type, url: "https://example.com/x" }), `${frame} ${type}`);
    }
  }

  assert.ok(allowed({ frame: `${SERVER}/`, type: "document", url: PAGE }));
  assert.ok(allowed({ frame: `${SERVER}/page/${ID.slice(1)}`, type: "image", url: "https://example.com/x" }));
});

test("a page frame loads its content and library files only", () => {
  for (const frame of [PAGE, CONTENT]) {
    assert.ok(allowed({ frame, type: "document", url: CONTENT }));
    assert.ok(allowed({ frame, type: "script", url: "https://cdn.jsdelivr.net/npm/x.js" }));
    assert.ok(allowed({ frame, type: "font", url: "https://fonts.gstatic.com/x.woff2" }));

    for (const [type, url] of [
      ["other", "http://127.0.0.1:9907/preconnect"],
      ["raw", "http://127.0.0.1:9907/preconnect"],
      ["image", "https://example.com/?typed=secret"],
      ["fetch", "https://cdn.jsdelivr.net/npm/x.js"],
      ["script", "https://cdn.jsdelivr.net.example.com/x.js"],
      ["document", `${PAGE}/content`],
      ["document", "https://example.com/"],
      ["fetch", `${SERVER}/v1/environment`],
    ]) {
      assert.ok(!allowed({ frame, type, url }), `${frame} ${type} ${url}`);
    }
  }
});

test("about frames reach only the shell's own origin and libraries", () => {
  for (const frame of ["about:srcdoc", "about:blank"]) {
    assert.ok(!allowed({ frame, type: "other", url: "https://example.com/preconnect" }));
    assert.ok(!allowed({ frame, type: "image", url: "https://example.com/x.png" }));
    assert.ok(allowed({ frame, type: "script", url: `${SERVER}/assets/mermaid.js`, party: "first-party" }));
    assert.ok(allowed({ frame, type: "style-sheet", url: "https://cdnjs.cloudflare.com/x.css" }));
    assert.ok(allowed({ frame, type: "document", url: "http://192.168.1.5:3000/" }));
  }
});
