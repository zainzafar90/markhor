import assert from "node:assert/strict";
import test from "node:test";

import { archiveConfirmSetting } from "./sidebar-confirm-settings.ts";

test("archive confirm defaults to ask and rejects junk", () => {
  assert.equal(archiveConfirmSetting.parse(null), "ask");
  assert.equal(archiveConfirmSetting.parse("nope"), "ask");
  assert.equal(archiveConfirmSetting.parse("skip"), "skip");
});
