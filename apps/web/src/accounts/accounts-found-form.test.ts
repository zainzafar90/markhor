import assert from "node:assert/strict";
import { test } from "node:test";

import { foundAccountForm } from "./accounts-form.ts";

test("a found folder pre-fills the existing account form without copying a login", () => {
  assert.deepEqual(foundAccountForm({ harness: "codex", folder: "/srv/codex-work" }), {
    harness: "codex",
    label: "codex-work",
    folder: "/srv/codex-work",
  });
});

test("unsupported account harnesses do not offer an invalid add action", () => {
  assert.equal(foundAccountForm({ harness: "opencode", folder: "/srv/open" }), null);
});
