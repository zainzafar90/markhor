import type { Block } from "../contract/block-contract.ts";

/* user text is immutable, so any page may fill it */
export function patchUserTexts(
  page: readonly Block[],
  missing: Set<string>,
  get: (blockId: string) => Block | undefined,
): Block[] {
  return page.flatMap((block) => {
    const current = get(block.block_id);

    if (
      !missing.has(block.block_id) ||
      block.kind !== "user_text" ||
      current?.kind !== "user_text"
    ) {
      return [];
    }

    missing.delete(block.block_id);
    return [{ ...current, text: block.text }];
  });
}
