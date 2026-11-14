import type { Block, BlockBody } from "../../contract/run/block-contract.ts";
import { toolBlockId } from "../../contract/run/block-ids.ts";
import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import type { BlockIndex } from "../store/transcript-blocks.ts";

type FoldLookup = Pick<BlockIndex, "get" | "nextOrdinal">;

function created(event: MarkhorEvent, lookup: FoldLookup, blockId: string, body: BlockBody): Block {
  return {
    block_id: blockId,
    ordinal: lookup.nextOrdinal(),
    command_id: event.command_id,
    run_id: event.run_id,
    ...body,
  };
}

export function foldToolResult(
  event: Extract<MarkhorEvent, { type: "run.tool_result" }>,
  lookup: FoldLookup,
): Block[] {
  const blockId = toolBlockId(event.run_id ?? "", event.data.tool_id);
  const existing = lookup.get(blockId);
  const { images } = event.data;
  const result = {
    is_error: event.data.is_error,
    output_preview: event.data.output_preview,
    blob_id: event.data.blob_id,
    ...(images !== undefined && { images }),
  };

  if (existing?.kind === "tool") {
    return [{ ...existing, ...result }];
  }

  const body: BlockBody = {
    kind: "tool",
    tool_id: event.data.tool_id,
    name: "",
    input_preview: "",
    input_blob_id: null,
    ...result,
  };

  return [created(event, lookup, blockId, body)];
}

export function foldToolCall(
  event: Extract<MarkhorEvent, { type: "run.tool_call" }>,
  lookup: FoldLookup,
): Block[] {
  const blockId = toolBlockId(event.run_id ?? "", event.data.tool_id);
  const existing = lookup.get(blockId);

  if (existing?.kind === "tool") {
    const { facts } = event.data;

    return [
      {
        ...existing,
        name: event.data.name,
        input_preview: event.data.input_preview,
        input_blob_id: event.data.input_blob_id,
        ...(facts !== undefined && { facts }),
      },
    ];
  }

  const body: BlockBody = {
    kind: "tool",
    ...event.data,
    is_error: null,
    output_preview: null,
    blob_id: null,
  };

  return [created(event, lookup, blockId, body)];
}
