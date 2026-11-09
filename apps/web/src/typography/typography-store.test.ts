import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { applyRootVars, readTypography, rootVars } from "./typography-store.ts";

const INDEX_HTML = join(import.meta.dirname, "..", "..", "index.html");

function memory(entries: Record<string, string>): Storage {
  const map = new Map(Object.entries(entries));

  return {
    getItem: (key: string) => map.get(key) ?? null,
    setItem: (key: string, value: string) => void map.set(key, value),
    removeItem: (key: string) => void map.delete(key),
  } as Storage;
}

function fakeRoot() {
  const style = new Map<string, string>();
  const attrs = new Map<string, string>();

  return {
    style: {
      setProperty: (name: string, value: string) => void style.set(name, value),
      removeProperty: (name: string) => void style.delete(name),
    },
    setAttribute: (name: string, value: string) => void attrs.set(name, value),
    removeAttribute: (name: string) => void attrs.delete(name),
    seen: () => ({ style: Object.fromEntries(style), attrs: Object.fromEntries(attrs) }),
  };
}

const SAVED = {
  "markhor.font.ui": 'Inter, Evil"; x',
  "markhor.font.code": "JetBrains Mono",
  "markhor.size.ui": "16",
  "markhor.size.prompt": "99",
  "markhor.size.code": "11.3",
  "markhor.smoothing": "auto",
  "markhor.chat-width": "wide",
};

test("defaults set nothing on the root", () => {
  const root = fakeRoot();

  applyRootVars(root as never, rootVars(readTypography(memory({}))));

  assert.deepEqual(root.seen(), { style: {}, attrs: {} });
});

test("saved settings become root variables", () => {
  const root = fakeRoot();

  applyRootVars(root as never, rootVars(readTypography(memory(SAVED))));

  assert.deepEqual(root.seen(), {
    style: {
      "--font-sans-user": '"Inter", "Evil x", ',
      "--font-mono-user": '"JetBrains Mono", ',
      "--ui-scale": String(16 / 14),
      "--prompt-size": "20px",
      "--code-size": "11.5px",
    },
    attrs: { "data-smoothing": "auto", "data-chat-width": "wide" },
  });
});

test("the first-paint script sets the same root state", () => {
  const html = readFileSync(INDEX_HTML, "utf8");
  const script = /<script id="typography-boot">([\s\S]*?)<\/script>/.exec(html)?.[1];

  assert.ok(script);

  const root = fakeRoot();
  const document = { documentElement: root };
  const localStorage = memory(SAVED);

  new Function("document", "localStorage", script)(document, localStorage);

  const expected = fakeRoot();

  applyRootVars(expected as never, rootVars(readTypography(localStorage)));
  assert.deepEqual(root.seen(), expected.seen());
});
