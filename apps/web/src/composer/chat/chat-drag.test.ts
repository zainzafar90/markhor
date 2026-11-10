import assert from "node:assert/strict";
import { test } from "node:test";

import { CHAT_DRAG_TYPE, chatSnippet, droppedChatSnippet } from "./chat-drag.ts";

const ID = "0b1c2d3e-4f50-4a6b-8c7d-9e0f1a2b3c4d";
const PAGE = "https://mk.example/app?c=other&x=1#top";

function transfer(value: string): DataTransfer {
  return { getData: (type: string) => (type === CHAT_DRAG_TYPE ? value : "") } as DataTransfer;
}

test("a chat becomes a same-page link", () => {
  assert.equal(chatSnippet(ID, "Fix [it]", PAGE), `[Fix it](https://mk.example/app?c=${ID}) `);
});

test("a bad id yields nothing", () => {
  assert.equal(chatSnippet("../x", "t", PAGE), null);
});

test("an empty title falls back", () => {
  assert.match(chatSnippet(ID, "  ", PAGE) ?? "", /^\[Chat\]/);
});

test("drops parse safely", () => {
  assert.equal(droppedChatSnippet(transfer("nope"), PAGE), null);
  assert.equal(droppedChatSnippet(transfer(JSON.stringify({ id: 4, title: "t" })), PAGE), null);
  assert.match(
    droppedChatSnippet(transfer(JSON.stringify({ id: ID, title: "t" })), PAGE) ?? "",
    /c=0b1c/,
  );
});

test("a trailing backslash cannot escape the bracket", () => {
  assert.match(chatSnippet(ID, "path\\", PAGE) ?? "", /^\[path\\\\\]\(/);
});

test("a backslash at the truncation edge stays escaped", () => {
  const snippet = chatSnippet(ID, `${"a".repeat(199)}\\b`, PAGE) ?? "";

  assert.match(snippet, /^\[a{199}\\\\\]\(/);
});
