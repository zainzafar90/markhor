import assert from "node:assert/strict";
import { test } from "node:test";

import { refreshLine, updatedText, type RefreshState } from "./usage-refresh-model.ts";

const IDLE: RefreshState = {
  isError: false,
  isFetching: false,
  isPaused: false,
  isPlaceholderData: false,
  error: null,
};
const AT = Date.parse("2026-10-25T09:00:00Z");

test("placeholder data's zero time is never shown as 1970", () => {
  assert.equal(updatedText(0), null);
  assert.equal(updatedText(null), null);

  const line = refreshLine({ ...IDLE, isPlaceholderData: true }, 0, "the last 7 days");

  assert.doesNotMatch(line.text, /1970/);
  assert.equal(line.text, "Loading…");
});

test("offline says loading waits and names the period still shown", () => {
  const line = refreshLine(
    { ...IDLE, isPaused: true, isPlaceholderData: true },
    AT,
    "the last 7 days",
  );

  assert.match(
    line.text,
    /^Offline: loading waits for the connection\. Showing the last 7 days from /,
  );
  assert.equal(line.failed, false);
});

test("a failed refresh keeps the last good time and is flagged", () => {
  const line = refreshLine({ ...IDLE, isError: true, error: new Error("timeout") }, AT, "x");

  assert.equal(line.failed, true);
  assert.match(line.text, /^Couldn't refresh: timeout\. Showing x from /);
});

test("a plain refresh and an idle reading read as before", () => {
  assert.equal(refreshLine({ ...IDLE, isFetching: true }, AT, "x").text, "Refreshing…");
  assert.match(refreshLine(IDLE, AT, "x").text, /^Updated /);
});
