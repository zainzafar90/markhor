import type { RewindPreview } from "../contract/transfer/rewind-contract.ts";
import type { BlockIndex } from "../transcript/store/transcript-blocks.ts";

export type PreparedRewind = { preview: RewindPreview; expected: number };

export async function prepareRewind(
  blocks: Pick<BlockIndex, "newestUserOrdinal">,
  load: () => Promise<RewindPreview>,
): Promise<PreparedRewind> {
  const expected = blocks.newestUserOrdinal();
  const preview = await load();

  return { preview, expected };
}
