import { parseMarkdown } from "./markdown-parse.ts";
import type { MdDocument } from "./markdown-tree.ts";

/* absent singleDollar means off */
export type ParseInput = { text: string; streaming: boolean; singleDollar?: boolean };

export type ParseRequest = ParseInput & { id: number };

export type ParseResponse =
  | { id: number; kind: "parsed"; doc: MdDocument; bytes: number }
  | { id: number; kind: "failed"; message: string };

/* UTF-16 size of the tree, a cache estimate */
function estimateBytes(doc: MdDocument): number {
  return JSON.stringify(doc).length * 2;
}

/* a parse error is permanent for that text */
export function answerParseRequest(request: ParseRequest): ParseResponse {
  try {
    const doc = parseMarkdown(request.text, request.streaming, {
      singleDollar: request.singleDollar === true,
    });

    return { id: request.id, kind: "parsed", doc, bytes: estimateBytes(doc) };
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);

    return { id: request.id, kind: "failed", message };
  }
}
