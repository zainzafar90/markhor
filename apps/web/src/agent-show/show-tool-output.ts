import type { Block } from "../contract/run/block-contract.ts";
import {
  MAX_CAPTION,
  MAX_FILES,
  MAX_QUESTION,
  MAX_RECAP,
  MAX_REPLIES,
  MAX_REPLY,
  boundedText,
  isRelativePath,
} from "./show-tool-limits.ts";

export const SHOW_FILE_TOOL = "mcp__markhor__show_file";
export const NEXT_STEP_TOOL = "mcp__markhor__next_step";

/* the server serves images up to this size */
export const MAX_IMAGE_BYTES = 8 * 1024 * 1024;

type ToolBlock = Extract<Block, { kind: "tool" }>;

export type ToolOutputSource = Pick<ToolBlock, "name" | "is_error" | "output_preview" | "blob_id">;

export type ShownFile = { path: string; size: number; kind: "image" | "file" };

export type ShowFile = { files: readonly ShownFile[]; caption: string | null };

export type NextStep = { recap: string; question: string | null; replies: readonly string[] };

type Json = Record<string, unknown>;

function isRecord(value: unknown): value is Json {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/* cut or failed output is untrusted */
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

  if (typeof path !== "string" || !isRelativePath(path) || typeof size !== "number") {
    return null;
  }

  if (!Number.isSafeInteger(size) || size < 0 || (kind !== "image" && kind !== "file")) {
    return null;
  }

  return { path, size, kind };
}

/* undefined: present but not text or over the limit */
function optionalText(value: unknown, max: number): string | null | undefined {
  if (value === undefined) {
    return null;
  }

  return typeof value === "string" ? (boundedText(value, max) ?? undefined) : undefined;
}

export function readShowFile(block: ToolOutputSource): ShowFile | null {
  const json = outputJson(block, SHOW_FILE_TOOL);
  const list = json?.["files"];
  const caption = optionalText(json?.["caption"], MAX_CAPTION);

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

  if (!Array.isArray(value) || value.length > MAX_REPLIES) {
    return null;
  }

  const texts = value.map((item) =>
    typeof item === "string" ? boundedText(item, MAX_REPLY) : null,
  );

  return texts.every((text) => text !== null) ? texts : null;
}

export function readNextStep(block: ToolOutputSource): NextStep | null {
  const json = outputJson(block, NEXT_STEP_TOOL);
  const recap = json?.["recap"];
  const question = optionalText(json?.["question"], MAX_QUESTION);
  const replies = readReplies(json?.["replies"]);

  const text = typeof recap === "string" ? boundedText(recap, MAX_RECAP) : null;

  if (text === null || question === undefined) {
    return null;
  }

  if (replies === null || (replies.length > 0 && question === null)) {
    return null;
  }

  return { recap: text, question, replies };
}
