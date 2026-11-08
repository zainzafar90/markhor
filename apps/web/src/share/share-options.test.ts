import assert from "node:assert/strict";
import { test } from "node:test";

import {
  buildRequest,
  defaultOptions,
  rangeProblem,
  reviewRequest,
  setInclude,
  utcOffsetMinutes,
} from "./share-options.ts";

test("by default tool steps are on and everything else is off", () => {
  assert.deepEqual(defaultOptions(null).include, {
    tools: true,
    tool_output: false,
    thinking: false,
    images: false,
    bookmarks: false,
  });
  assert.equal(defaultOptions(null).format, "markdown");
});

test("Share from here presets the start of the range and leaves the end open", () => {
  const options = defaultOptions(41);

  assert.deepEqual(options.range, { from: 41, to: null });
});

test("a whole-chat request carries no range at all", () => {
  const request = buildRequest(defaultOptions(null), 0, true);

  assert.equal("from_ordinal" in request, false);
  assert.equal("to_ordinal" in request, false);
  assert.equal(request.preview, true);
});

test("a range request carries both ends and the readers zone", () => {
  const options = { ...defaultOptions(5), range: { from: 5, to: 21 } };
  const request = buildRequest(options, -300, false);

  assert.equal(request.from_ordinal, 5);
  assert.equal(request.to_ordinal, 21);
  assert.equal(request.utc_offset_minutes, -300);
});

test("the review asks for the whole range, never a cut preview", () => {
  const request = reviewRequest({ ...defaultOptions(5), range: { from: 5, to: 21 } }, 0);

  assert.equal(request.preview, false);
  assert.equal(request.from_ordinal, 5);
  assert.equal(request.to_ordinal, 21);
});

test("turning tool steps off also turns their output off", () => {
  const withOutput = setInclude(defaultOptions(null), "tool_output", true);

  assert.equal(withOutput.include.tool_output, true);
  assert.deepEqual(setInclude(withOutput, "tools", false).include, {
    tools: false,
    tool_output: false,
    thinking: false,
    images: false,
    bookmarks: false,
  });
});

test("tool output cannot be turned on while tool steps are off", () => {
  const off = setInclude(defaultOptions(null), "tools", false);

  assert.equal(setInclude(off, "tool_output", true).include.tool_output, false);
});

test("a range that ends before it starts is named as a problem", () => {
  assert.equal(rangeProblem({ from: 9, to: 3 }), "The end of the range comes before its start.");
  assert.equal(rangeProblem({ from: 3, to: 9 }), null);
  assert.equal(rangeProblem({ from: null, to: 9 }), null);
});

test("the zone offset is minutes east of UTC", () => {
  assert.equal(
    utcOffsetMinutes(new Date("2026-10-26T12:00:00Z"), () => 300),
    -300,
  );
  assert.equal(
    utcOffsetMinutes(new Date("2026-10-26T12:00:00Z"), () => -330),
    330,
  );
});
