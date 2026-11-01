import assert from "node:assert/strict";
import { test } from "node:test";

import { maskToolBody } from "./tool-secret-mask.ts";

test("input and output previews are both masked", () => {
  const body = maskToolBody({
    input_preview: '{"command":"login --password hunter2"}',
    output_preview: "Authorization: Bearer abc123xyz789\npassword=hunter2",
  });

  assert.ok(!body.input.includes("hunter2"), body.input);
  assert.ok(!(body.output ?? "").includes("hunter2"), String(body.output));
  assert.ok(!(body.output ?? "").includes("abc123xyz789"), String(body.output));
});

test("a missing output stays missing, not empty", () => {
  assert.equal(maskToolBody({ input_preview: "ls", output_preview: null }).output, null);
});

test("token counts survive masking", () => {
  const body = maskToolBody({ input_preview: "ls", output_preview: "max_tokens: 4096" });

  assert.equal(body.output, "max_tokens: 4096");
});
