import type { ApiResult } from "../../api/markhor-api.ts";
import type { BlockPage } from "../../contract/run/block-contract.ts";
import type { TranscriptSource } from "./transcript-store-types.ts";

export async function readTranscriptPage(
  source: TranscriptSource,
  conversationId: string,
  before: number | null,
  target: number | null,
  isCurrent: () => boolean,
): Promise<ApiResult<BlockPage> | { kind: "superseded" }> {
  const result = await source.getBlocks(conversationId, before);

  if (!isCurrent()) {
    return { kind: "superseded" };
  }

  if (result.kind !== "ok" || target === null) {
    return result;
  }

  const page = result.value;

  if (
    page.blocks.some((block) => block.ordinal === target) ||
    page.next_before === null ||
    page.next_before <= target
  ) {
    return result;
  }

  /* descending pages must start at the target */
  const exact = await source.getBlocks(conversationId, target + 1);

  return isCurrent() ? exact : { kind: "superseded" };
}
