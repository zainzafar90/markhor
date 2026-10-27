import assert from "node:assert/strict";
import { test } from "node:test";

import { showsChatsHeading } from "./sidebar-chats-heading.ts";

test("an empty Chats heading hides once chats loaded and others exist, since it only adds noise", () => {
  assert.equal(showsChatsHeading({ count: 0, load: "ready", empty: false }), false);
  assert.equal(showsChatsHeading({ count: 2, load: "ready", empty: false }), true);
});

test("the Chats heading stays while it carries loading, failure or the empty-state note", () => {
  assert.equal(showsChatsHeading({ count: 0, load: "pending", empty: false }), true);
  assert.equal(showsChatsHeading({ count: 0, load: "failed", empty: false }), true);
  assert.equal(showsChatsHeading({ count: 0, load: "ready", empty: true }), true);
});
