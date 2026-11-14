import type { Block } from "../../contract/run/block-contract.ts";
import type { AttachmentRef } from "../../contract/workspace/attachment-contract.ts";
import { toolFactsOf } from "../../contract/run/tool-facts-contract.ts";

export const MAX_STEP_THUMBS = 3;

const IMAGE_FILE = /\.(?:png|jpe?g|webp|gif)$/i;
const SHOT_PATH = /(\/[^\s"'`()<>]+\.(?:png|jpe?g|webp|gif))/i;

/* screenshot tools name the file in the result */
function shotPathOf(tool: Extract<Block, { kind: "tool" }>): string | null {
  if (!tool.name.toLowerCase().includes("screenshot")) {
    return null;
  }

  return SHOT_PATH.exec(tool.output_preview ?? "")?.[1] ?? null;
}

/* image a step reads or makes */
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

export type StepImage = { kind: "kept"; ref: AttachmentRef } | { kind: "path"; path: string };

export function stepImageKey(image: StepImage): string {
  return image.kind === "kept" ? `kept:${image.ref.attachment_id}` : `path:${image.path}`;
}

/* kept copy wins over path read */
export function stepImagesOf(block: Block | undefined): StepImage[] {
  if (block?.kind !== "tool") {
    return [];
  }

  const kept = (block.images ?? []).filter((ref) => ref.kind === "image");

  if (kept.length > 0) {
    return kept.map((ref) => ({ kind: "kept", ref }));
  }

  const path = imagePathOf(block);

  return path === null ? [] : [{ kind: "path", path }];
}

/* distinct images in order, at most three */
export function stepImages(blocks: readonly (Block | undefined)[]): StepImage[] {
  const found = new Map<string, StepImage>();

  for (const block of blocks) {
    for (const image of stepImagesOf(block)) {
      if (found.size < MAX_STEP_THUMBS) {
        found.set(stepImageKey(image), image);
      }
    }

    if (found.size === MAX_STEP_THUMBS) {
      break;
    }
  }

  return [...found.values()];
}
