import type { Block } from "../contract/run/block-contract.ts";

export const SHOW_FILE_TOOL = "mcp__markhor__show_file";
export const NEXT_STEP_TOOL = "mcp__markhor__next_step";

/* the server serves images up to this size */
export const MAX_IMAGE_BYTES = 8 * 1024 * 1024;

const MAX_FILES = 4;

type ToolBlock = Extract<Block, { kind: "tool" }>;

export type ToolOutputSource = Pick<ToolBlock, "name" | "is_error" | "output_preview" | "blob_id">;

export type ShownFile = { path: string; size: number; kind: "image" | "file" };

export type ShowFile = { files: readonly ShownFile[]; caption: string | null };

export type NextStep = { recap: string; question: string | null; replies: readonly string[] };

type Json = Record<string, unknown>;

function isRecord(value: unknown): value is Json {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/* a cut, failed or empty result is not trusted */
function outputJson(block: ToolOutputSource, tool: string): Json | null {
  if (block.name !== tool || block.is_error === true || block.blob_id !== null) {
    return null;
  }

  if (block.output_preview === null) {
    return null;
  }

  try {
    const parsed: unknown = JSON.parse(block.output_preview);

    return isRecord(parsed) ? parsed : null;
  } catch {
    return null;
  }
}

function readFile(value: unknown): ShownFile | null {
  if (!isRecord(value)) {
    return null;
  }

  const { path, size, kind } = value;

  if (typeof path !== "string" || path === "" || typeof size !== "number") {
    return null;
  }

  if (!Number.isSafeInteger(size) || size < 0 || (kind !== "image" && kind !== "file")) {
    return null;
  }

  return { path, size, kind };
}

/* undefined: present but not text */
function optionalText(value: unknown): string | null | undefined {
  if (value === undefined) {
    return null;
  }

  return typeof value === "string" ? value : undefined;
}

export function readShowFile(block: ToolOutputSource): ShowFile | null {
  const json = outputJson(block, SHOW_FILE_TOOL);
  const list = json?.["files"];
  const caption = optionalText(json?.["caption"]);

  if (!Array.isArray(list) || list.length === 0 || list.length > MAX_FILES) {
    return null;
  }

  const files = list.map(readFile);

  if (caption === undefined || files.some((file) => file === null)) {
    return null;
  }

  return { files: files.filter((file) => file !== null), caption };
}

function readReplies(value: unknown): readonly string[] | null {
  if (value === undefined) {
    return [];
  }

  if (!Array.isArray(value) || !value.every((item) => typeof item === "string" && item !== "")) {
    return null;
  }

  return value;
}

export function readNextStep(block: ToolOutputSource): NextStep | null {
  const json = outputJson(block, NEXT_STEP_TOOL);
  const recap = json?.["recap"];
  const question = optionalText(json?.["question"]);
  const replies = readReplies(json?.["replies"]);

  if (typeof recap !== "string" || recap.trim() === "" || question === undefined) {
    return null;
  }

  if (replies === null || (replies.length > 0 && question === null)) {
    return null;
  }

  return { recap, question, replies };
}
