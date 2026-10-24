export interface TranscriptBlock {
  id: string;
  seq: number;
  message_id: number;
  kind: string;
  text: string;
  asset: string | null;
  line_count: number | null;
}

export interface TranscriptPage {
  fixture: string;
  blocks: TranscriptBlock[];
  before: number | null;
  totalBlocks: number;
}

export function parsePage(value: unknown): TranscriptPage {
  if (
    typeof value !== "object" ||
    value === null ||
    !("blocks" in value) ||
    !Array.isArray(value.blocks) ||
    value.blocks.length > 100 ||
    !("fixture" in value) ||
    typeof value.fixture !== "string" ||
    !("before" in value) ||
    !(value.before === null || Number.isSafeInteger(value.before)) ||
    !("totalBlocks" in value) ||
    !Number.isSafeInteger(value.totalBlocks)
  ) {
    throw new Error("Invalid transcript page");
  }
  for (const block of value.blocks) {
    if (
      typeof block !== "object" ||
      block === null ||
      typeof block.id !== "string" ||
      !Number.isSafeInteger(block.seq) ||
      !Number.isSafeInteger(block.message_id) ||
      typeof block.kind !== "string" ||
      typeof block.text !== "string" ||
      !(block.asset === null || ["code", "diff", "single-line", "output"].includes(block.asset)) ||
      !(block.line_count === null || Number.isSafeInteger(block.line_count))
    ) {
      throw new Error("Invalid transcript block");
    }
  }
  return value as TranscriptPage;
}
