import assert from "node:assert/strict";
import { test } from "node:test";

import { memoryStorage } from "../../send/send-test-kit.ts";
import { parseAddress } from "../preview-address.ts";
import { SEARCH_ENGINES, parseSearchEngine, searchUrl } from "./preview-search-engines.ts";
import { isSearchText } from "./preview-search-text.ts";
import { readSearchEngine } from "./preview-search-store.ts";
import { submitTyped } from "./preview-search-submit.ts";

test("words and bare names are searches", () => {
  for (const text of ["how to center a div", "foo", "hello?", "a b.c", "foo/bar"]) {
    assert.equal(isSearchText(text), true, text);
  }
});

test("addresses are not searches and parse as before", () => {
  const same = [
    "localhost:3000",
    "127.0.0.1:5173/x",
    "example.com/path",
    "http://a.test",
    "foo.localhost",
    "3000",
    "/docs",
    ":8080",
    "https://example.com",
    "[::1]:3000",
    "mailto:a@b.c",
    "ftp://x",
  ];

  for (const text of same) {
    assert.equal(isSearchText(text), false, text);
  }

  assert.deepEqual(parseAddress("localhost:3000"), { kind: "local", port: 3000, path: "/" });
  assert.equal(parseAddress("127.0.0.1:5173/x").kind, "local");
  assert.equal(parseAddress("example.com/path").kind, "external");
  assert.equal(parseAddress("http://a.test").kind, "external");
  assert.equal(parseAddress("foo.localhost").kind, "external");
});

test("address-shaped text with spaces is never searched", () => {
  const local = ["localhost:3000/a b", "http://127.0.0.1:5173/my page", "192.168.1.5/x y"];

  for (const text of [...local, "example.com/a b", "foo.localhost/x y"]) {
    assert.equal(isSearchText(text), false, text);
  }

  const went: string[] = [];
  const go = (text: string): string | null => {
    went.push(text);

    return null;
  };

  assert.equal(
    submitTyped("localhost:3000/a b", "bing", go, () => assert.fail("searched")),
    null,
  );
  assert.deepEqual(went, ["localhost:3000/a%20b"]);
  assert.equal(parseAddress("localhost:3000/a%20b").kind, "local");
  assert.equal(parseAddress("192.168.1.5/x%20y").kind, "external");
  assert.equal(isSearchText("see example.com/x y"), true);
});

test("relative and port-first text with spaces is never searched", () => {
  const went: string[] = [];
  const go = (text: string): string | null => {
    went.push(text);

    return null;
  };

  for (const text of ["/private report", "5173/private report?key=red blue", ":5173/a b"]) {
    assert.equal(isSearchText(text), false, text);
    submitTyped(text, "bing", go, () => assert.fail("searched"));
  }

  assert.deepEqual(went, [
    "/private%20report",
    "5173/private%20report?key=red%20blue",
    ":5173/a%20b",
  ]);

  for (const text of ["how to center a div", "react 19 release notes", "what is 5173"]) {
    assert.equal(isSearchText(text), true, text);
  }
});

test("empty and huge text are not searches", () => {
  assert.equal(isSearchText("  "), false);
  assert.equal(isSearchText("a ".repeat(300)), false);
});

test("the query is encoded and off has no url", () => {
  assert.equal(searchUrl("google", "a&b c#d"), "https://www.google.com/search?q=a%26b%20c%23d");
  assert.equal(searchUrl("off", "x"), null);

  for (const engine of SEARCH_ENGINES.filter((e) => e !== "off")) {
    assert.match(searchUrl(engine, "x") ?? "", /^https:\/\//);
  }
});

test("a stored engine reads back and a bad one is the default", () => {
  const storage = memoryStorage();

  assert.equal(readSearchEngine(storage), "duckduckgo");
  storage.setItem("markhor.preview.search", "kagi");
  assert.equal(readSearchEngine(storage), "kagi");
  storage.setItem("markhor.preview.search", "evil");
  assert.equal(readSearchEngine(storage), "duckduckgo");
  assert.equal(parseSearchEngine(null), "duckduckgo");
  assert.equal(readSearchEngine(null), "duckduckgo");
});

test("submit searches words, passes addresses on, and off keeps today", () => {
  const opened: string[] = [];
  const went: string[] = [];
  const go = (text: string): string | null => {
    went.push(text);

    return "reason";
  };
  const open = (url: string): void => void opened.push(url);

  assert.equal(submitTyped(" two words ", "bing", go, open), null);
  assert.deepEqual(opened, ["https://www.bing.com/search?q=two%20words"]);
  assert.equal(submitTyped("localhost:3000", "bing", go, open), "reason");
  assert.equal(submitTyped("two words", "off", go, open), "reason");
  assert.deepEqual(went, ["localhost:3000", "two words"]);
  assert.equal(opened.length, 1);
});
