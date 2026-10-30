import assert from "node:assert/strict";
import { test } from "node:test";

import { chooseChats } from "./sidebar-chats-navigation.ts";

function rig(open: boolean) {
  const calls: string[] = [];
  const drawer = { open, setOpen: (next: boolean) => calls.push(`drawer:${next}`) };

  return { calls, drawer, leave: () => calls.push("leave") };
}

test("Chats leaves settings and leaves the list alone", () => {
  const { calls, drawer, leave } = rig(false);

  chooseChats(true, drawer, "medium", leave);
  assert.deepEqual(calls, ["leave"]);
});

test("at medium Chats opens a closed list and closes an open one", () => {
  const closed = rig(false);
  const opened = rig(true);

  chooseChats(false, closed.drawer, "medium", closed.leave);
  chooseChats(false, opened.drawer, "medium", opened.leave);
  assert.deepEqual(closed.calls, ["drawer:true"]);
  assert.deepEqual(opened.calls, ["drawer:false"]);
});

test("where the list is a column or a phone sheet Chats does nothing to the drawer", () => {
  const wide = rig(false);
  const phone = rig(false);

  chooseChats(false, wide.drawer, null, wide.leave);
  chooseChats(false, phone.drawer, "phone", phone.leave);
  assert.deepEqual([...wide.calls, ...phone.calls], []);
});
