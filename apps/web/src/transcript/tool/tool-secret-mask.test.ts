import assert from "node:assert/strict";
import { test } from "node:test";

import { maskedArgs, maskToolBody } from "./tool-secret-mask.ts";

test("mcp arguments mask by key, nested and in arrays", () => {
  const shown = maskedArgs({
    api_key: "review-secret-value",
    query: "cats",
    auth: { password: "p4ss-word", name: "bo" },
    list: [{ token: "tok-123456" }, { id: 7 }],
  });
  const text = JSON.stringify(shown);

  assert.equal(shown["api_key"], "[hidden]");
  assert.equal(shown["query"], "cats");
  assert.ok(!text.includes("p4ss-word"), text);
  assert.ok(!text.includes("tok-123456"), text);
  assert.ok(text.includes('"name":"bo"') && text.includes('"id":7'), text);
});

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
