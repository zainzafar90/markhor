import assert from "node:assert/strict";
import { test } from "node:test";

import {
  chatPath,
  clickedChat,
  clickedView,
  openInWindow,
  openScheduleInWindow,
  pickWindow,
  schedulePath,
  type OpenTarget,
} from "./push-click-route.ts";
import { FALLBACK_NOTICE, readPushNotice } from "./push-notice-read.ts";

const CHAT = "01920000-0000-7000-8000-00000000c001";

function window(name: string, focused: boolean, visibilityState: string) {
  return { name, focused, visibilityState };
}

test("tapping a notification opens that chat's URL", () => {
  assert.equal(chatPath(clickedChat({ conversationId: CHAT })), `/?c=${CHAT}`);
});

test("a tap without a readable chat opens the chat list, never a crafted path", () => {
  assert.equal(chatPath(clickedChat({ conversationId: "//evil.test" })), "/");
  assert.equal(chatPath(clickedChat(null)), "/");
  assert.equal(chatPath(clickedChat({})), "/");
  assert.equal(chatPath(clickedChat({ conversationId: FALLBACK_NOTICE.conversationId })), "/");
});

test("an open window is reused: focused first, then visible, then any", () => {
  const hidden = window("hidden", false, "hidden");
  const visible = window("visible", false, "visible");
  const focused = window("focused", true, "visible");

  assert.equal(pickWindow([hidden, visible, focused])?.name, "focused");
  assert.equal(pickWindow([hidden, visible])?.name, "visible");
  assert.equal(pickWindow([hidden])?.name, "hidden");
  assert.equal(pickWindow([]), null);
});

test("the worker shows the server's notice and nothing it can't read", () => {
  const notice = { conversation_id: CHAT, title: "Fix queue", body: "Finished", tag: "t" };

  assert.deepEqual(readPushNotice(notice), {
    conversationId: CHAT,
    opens: "chat",
    title: "Fix queue",
    body: "Finished",
    tag: "t",
  });
  assert.equal(readPushNotice({ ...notice, conversation_id: "x" }), null);
  assert.equal(readPushNotice({ ...notice, title: "" }), null);
  assert.equal(readPushNotice({ ...notice, body: "x".repeat(500) }), null);
  assert.equal(readPushNotice("Finished"), null);
});

test("a notice with no chat opens the schedule view of the server that sent it", () => {
  const notice = { conversation_id: null, title: "Nightly", body: "Missed", tag: "t" };
  const read = readPushNotice(notice);

  assert.equal(read?.conversationId, null);
  assert.equal(read?.opens, "schedule");
  assert.equal(readPushNotice({ ...notice, conversation_id: CHAT })?.opens, "chat");
  assert.equal(readPushNotice({ title: "x", body: "y", tag: "t" }), null);
  assert.equal(FALLBACK_NOTICE.opens, "chat");
  assert.equal(
    schedulePath("https://mac.test:8443"),
    "/?view=schedule&env=https%3A%2F%2Fmac.test%3A8443",
  );
  assert.equal(clickedView({ opens: "schedule" }), "schedule");
  assert.equal(clickedView({ opens: "other" }), "chat");
  assert.equal(clickedView(null), "chat");
});

test("a schedule tap focuses the open window and sends it to the schedule", async () => {
  const target = page(true);

  await openScheduleInWindow(target, "/?view=schedule&env=x");

  assert.deepEqual(target.visited, ["/?view=schedule&env=x"]);
});

function page(answers: boolean, focuses = true): OpenTarget & { visited: string[] } {
  const visited: string[] = [];

  return {
    visited,
    focus: () => (focuses ? Promise.resolve() : Promise.reject(new Error("no focus"))),
    postMessage(_message, transfer) {
      const [port] = transfer;

      if (answers && port instanceof MessagePort) {
        port.postMessage("ok");
      }
    },
    navigate(url) {
      visited.push(url);
      return Promise.resolve();
    },
  };
}

test("a page that answers the tap is left where it is", async () => {
  const target = page(true);

  await openInWindow(target, CHAT, 50);

  assert.deepEqual(target.visited, []);
});

test("a page that never answers is sent to the chat's URL", async () => {
  const target = page(false);

  await openInWindow(target, CHAT, 20);

  assert.deepEqual(target.visited, [`/?c=${CHAT}`]);
});

test("a window that refuses focus is still sent to the chat", async () => {
  const target = page(true, false);

  await openInWindow(target, CHAT, 20);

  assert.deepEqual(target.visited, [`/?c=${CHAT}`]);
});
