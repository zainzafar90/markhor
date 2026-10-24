import assert from "node:assert/strict";
import { test } from "node:test";

import { commitTemplate, messageToSend, publishLabel } from "./publish-copy.ts";

test("the button names what it will do", () => {
  assert.equal(publishLabel(true), "Commit, push & create PR");
  assert.equal(publishLabel(false), "Publish to GitHub");
});

test("the template is the title, a blank line, then one line per file", () => {
  const template = commitTemplate("Landing page hero", [{ path: "a.ts" }, { path: "b.css" }]);

  assert.equal(template, "Landing page hero\n\n- a.ts\n- b.css");
  assert.equal(messageToSend(template, template), null);
  assert.equal(messageToSend("   ", template), null);
  assert.equal(messageToSend("Hero section", template), "Hero section");
});
