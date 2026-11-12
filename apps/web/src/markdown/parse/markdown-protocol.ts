import { parseMarkdown } from "./markdown-parse.ts";
import { parseTail } from "../incremental/markdown-tail-parse.ts";
import type { Freeze, TailBase } from "../incremental/markdown-tail-types.ts";
import type { MdDocument } from "./markdown-tree.ts";

/* absent singleDollar means off */
export type ParseInput = { text: string; streaming: boolean; singleDollar?: boolean };

/* base: text is the tail after frozen blocks */
export type ParseRequest = ParseInput & { id: number; base?: TailBase };

export type ParseResponse =
  | { id: number; kind: "parsed"; doc: MdDocument; bytes: number; freeze?: Freeze }
  | { id: number; kind: "failed"; message: string };

/* UTF-16 size of the tree, a cache estimate */
function estimateBytes(doc: MdDocument): number {
  return JSON.stringify(doc).length * 2;
}

function answerTail(request: ParseRequest, base: TailBase): ParseResponse {
  const { doc, freeze } = parseTail(
    request.text,
    { singleDollar: request.singleDollar === true },
    base,
  );

  return {
    id: request.id,
    kind: "parsed",
    doc,
    bytes: estimateBytes(doc),
    ...(freeze !== null && { freeze }),
  };
}

/* a parse error is permanent for that text */
export function answerParseRequest(request: ParseRequest): ParseResponse {
  try {
    if (request.base !== undefined) {
      return answerTail(request, request.base);
    }

    const doc = parseMarkdown(request.text, request.streaming, {
      singleDollar: request.singleDollar === true,
    });

    return { id: request.id, kind: "parsed", doc, bytes: estimateBytes(doc) };
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);

    return { id: request.id, kind: "failed", message };
  }
}
