import assert from "node:assert/strict";
import { test } from "node:test";

import { readEvent } from "../../contract/run/event-contract.ts";
import { createBlockIndex } from "../store/transcript-blocks.ts";
import { foldToolCall } from "./transcript-fold-tool.ts";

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
