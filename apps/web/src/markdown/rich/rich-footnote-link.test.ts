import assert from "node:assert/strict";
import { test } from "node:test";

import { footnoteLink } from "./rich-footnote-link.ts";

test("footnote URLs identify the note inside its own reply", () => {
  const first = footnoteLink("reply-one", 1);
  const other = footnoteLink("reply-two", 1);
  const unusual = footnoteLink("reply /?#", 2);

  assert.equal(first.href, `#${encodeURIComponent(first.id)}`);
  assert.notEqual(first.href, other.href);
  assert.equal(decodeURIComponent(unusual.href.slice(1)), unusual.id);
});
