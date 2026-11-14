import assert from "node:assert/strict";
import { test } from "node:test";

import { readEvent } from "../../contract/run/event-contract.ts";
import { createBlockIndex } from "../store/transcript-blocks.ts";
import { foldToolCall, foldToolResult } from "./transcript-fold-tool.ts";

function toolCall(
  inputPreview: string,
  inputBlobId: string | null,
): Parameters<typeof foldToolCall>[0] {
  const event = readEvent({
    environment_id: "01920000-0000-7000-8000-00000000e001",
    journal_generation: 1,
    seq: 9,
    conversation_id: "01920000-0000-7000-8000-00000000c001",
    run_id: "01920000-0000-7000-8000-00000000b001",
    command_id: "01920000-0000-7000-8000-00000000a001",
    at: "2026-10-24T03:00:00Z",
    type: "run.tool_call",
    data: {
      tool_id: "t1",
      name: "Bash",
      input_preview: inputPreview,
      input_blob_id: inputBlobId,
    },
  });

  if (event.type !== "run.tool_call") {
    throw new Error("expected a tool call event");
  }

  return event;
}

test("a later call for the same tool replaces its input and blob in place", () => {
  const index = createBlockIndex();
  const first = foldToolCall(toolCall("{}", null), index);

  index.upsert(first);

  const [updated] = foldToolCall(toolCall('{"command":"ls"}', "b1"), index);

  assert.ok(updated?.kind === "tool");
  assert.equal(updated.input_preview, '{"command":"ls"}');
  assert.equal(updated.input_blob_id, "b1");
  assert.equal(updated.ordinal, first[0]?.ordinal);
});

const KEPT = {
  attachment_id: "01920000-0000-7000-8000-0000000a7101",
  name: "tool-image-1.png",
  mime: "image/png",
  kind: "image",
  size: 10,
  width: null,
  height: null,
  thumbnail: false,
};

function toolResult(images: unknown[] | undefined): Parameters<typeof foldToolResult>[0] {
  const event = readEvent({
    environment_id: "01920000-0000-7000-8000-00000000e001",
    journal_generation: 1,
    seq: 10,
    conversation_id: "01920000-0000-7000-8000-00000000c001",
    run_id: "01920000-0000-7000-8000-00000000b001",
    command_id: "01920000-0000-7000-8000-00000000a001",
    at: "2026-11-14T03:00:00Z",
    type: "run.tool_result",
    data: {
      tool_id: "t1",
      is_error: false,
      output_preview: "",
      blob_id: null,
      ...(images !== undefined && { images }),
    },
  });

  if (event.type !== "run.tool_result") {
    throw new Error("expected a tool result event");
  }

  return event;
}

test("a result's kept images land on its tool block", () => {
  const index = createBlockIndex();

  index.upsert(foldToolCall(toolCall("{}", null), index));

  const [updated] = foldToolResult(toolResult([KEPT]), index);

  assert.ok(updated?.kind === "tool");
  assert.equal(updated.images?.[0]?.attachment_id, KEPT.attachment_id);
});

test("a result without images leaves the block without any", () => {
  const index = createBlockIndex();

  index.upsert(foldToolCall(toolCall("{}", null), index));

  const [updated] = foldToolResult(toolResult(undefined), index);

  assert.ok(updated?.kind === "tool");
  assert.equal(updated.images, undefined);
});
