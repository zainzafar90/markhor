import assert from "node:assert/strict";
import test from "node:test";

import { archiveConfirmSetting, unpinConfirmSetting } from "./sidebar-confirm-settings.ts";

test("archive confirm defaults to ask and rejects junk", () => {
  assert.equal(archiveConfirmSetting.parse(null), "ask");
  assert.equal(archiveConfirmSetting.parse("nope"), "ask");
  assert.equal(archiveConfirmSetting.parse("skip"), "skip");
});

test("unpin confirm defaults to skip and rejects junk", () => {
  assert.equal(unpinConfirmSetting.parse(null), "skip");
  assert.equal(unpinConfirmSetting.parse("nope"), "skip");
  assert.equal(unpinConfirmSetting.parse("ask"), "ask");
});
