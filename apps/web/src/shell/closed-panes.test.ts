import assert from "node:assert/strict";
import { test } from "node:test";

import { rememberClosed, takeClosed, type ClosedPane } from "./closed-panes.ts";

test("the last closed pane comes back first", () => {
  const closed = rememberClosed(rememberClosed([], "diff"), "terminal");

  assert.deepEqual(takeClosed(closed), { pane: "terminal", rest: ["diff"] });
});

test("closing a pane again moves it to the front once", () => {
  const closed = rememberClosed(rememberClosed(rememberClosed([], "diff"), "files"), "diff");

  assert.deepEqual(closed, ["diff", "files"]);
});

test("repeated closes never grow past the pane count", () => {
  const panes: ClosedPane[] = ["panel", "diff", "pr", "files", "terminal", "preview"];
  let closed: readonly ClosedPane[] = [];

  for (let round = 0; round < 3; round += 1) {
    for (const pane of panes) {
      closed = rememberClosed(closed, pane);
    }
  }

  assert.equal(closed.length, panes.length);
});

test("an empty list gives nothing back", () => {
  assert.equal(takeClosed([]), null);
});
