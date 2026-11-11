import type { Block } from "../../contract/run/block-contract.ts";
import { toolFactsOf } from "../../contract/run/tool-facts-contract.ts";

export const MAX_STEP_THUMBS = 3;

const IMAGE_FILE = /\.(?:png|jpe?g|webp|gif)$/i;
const SHOT_PATH = /(\/[^\s"'`()<>]+\.(?:png|jpe?g|webp|gif))/i;

/* a screenshot tool names its file in its result */
function shotPathOf(tool: Extract<Block, { kind: "tool" }>): string | null {
  if (!tool.name.toLowerCase().includes("screenshot")) {
    return null;
  }

  return SHOT_PATH.exec(tool.output_preview ?? "")?.[1] ?? null;
}

/* the image file a step reads or makes, if any */
export function imagePathOf(block: Block | undefined): string | null {
  if (block?.kind !== "tool") {
    return null;
  }

  const { kind, target } = toolFactsOf(block);

  if (kind === "read") {
    return target !== null && IMAGE_FILE.test(target) ? target : null;
  }

  return kind === "mcp" ? shotPathOf(block) : null;
}

/* distinct image paths in order, at most three */
export function stepImagePaths(blocks: readonly (Block | undefined)[]): string[] {
  const found = new Set<string>();

  for (const block of blocks) {
    const path = imagePathOf(block);

    if (path !== null) {
      found.add(path);
    }

    if (found.size === MAX_STEP_THUMBS) {
      break;
    }
  }

  return [...found];
}
