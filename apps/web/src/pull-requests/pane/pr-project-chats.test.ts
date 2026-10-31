import assert from "node:assert/strict";
import { test } from "node:test";

import { projectPrChats } from "./pr-project-chats.ts";

test("project PR actions offer only active chats in that project", () => {
  const chats = [
    { conversation_id: "target", title: "Review", project_id: "project", archived: false },
    { conversation_id: "other", title: "Other", project_id: "other", archived: false },
    { conversation_id: "archived", title: "Old", project_id: "project", archived: true },
  ];

  assert.deepEqual(projectPrChats(chats, "project"), [chats[0]]);
});
