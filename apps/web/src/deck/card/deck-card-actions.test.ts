import assert from "node:assert/strict";
import { test } from "node:test";

import { sideMenuItems } from "../../shell/side-chat/side-chat-menu.ts";
import { deckCardActions } from "./deck-card-actions.ts";

test("Deck card menu copies the exact local or worktree branch name", () => {
  for (const branch of ["feature/local", "markhor/worktree"]) {
    const copied: string[] = [];
    let shelved = 0;
    const items = deckCardActions(
      branch,
      (name) => copied.push(name),
      () => {
        shelved += 1;
      },
    );

    items.find((item) => item.id === "copy-branch")?.run();
    assert.deepEqual(copied, [branch]);
    items.find((item) => item.id === "shelve")?.run();
    assert.equal(shelved, 1);
  }
});

test("Deck card menu omits branch copy when no branch is known", () => {
  assert.deepEqual(
    deckCardActions(
      null,
      () => {},
      () => {},
    ).map((item) => item.id),
    ["shelve"],
  );
});

test("Deck card offers Open to the side on desktop only", () => {
  assert.deepEqual(
    sideMenuItems("c1", null, true).map((item) => item.label),
    ["Open to the side"],
  );
  assert.deepEqual(sideMenuItems("c1", null, false), []);
});
