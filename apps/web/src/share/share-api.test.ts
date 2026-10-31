import assert from "node:assert/strict";
import { test } from "node:test";

import type { ShareRequest } from "../contract/transfer/share-contract.ts";
import { shareQuery } from "./share-api.ts";

const REQUEST: ShareRequest = {
  format: "html",
  include: { tools: true, tool_output: false, thinking: true, images: false, bookmarks: false },
  utc_offset_minutes: -300,
  preview: true,
};

test("the request travels as one flat query the server reads", () => {
  assert.equal(
    shareQuery(REQUEST),
    "?format=html&tools=true&tool_output=false&thinking=true&images=false&bookmarks=false&utc_offset_minutes=-300&preview=true",
  );
});

test("a range adds its two ends and an open range adds none", () => {
  assert.match(
    shareQuery({ ...REQUEST, from_ordinal: 5, to_ordinal: 21 }),
    /from_ordinal=5&to_ordinal=21/,
  );
  assert.doesNotMatch(shareQuery(REQUEST), /ordinal/);
  assert.match(shareQuery({ ...REQUEST, from_ordinal: 5 }), /from_ordinal=5/);
  assert.doesNotMatch(shareQuery({ ...REQUEST, from_ordinal: 5 }), /to_ordinal/);
});
