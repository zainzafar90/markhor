import { fromMarkdown } from "mdast-util-from-markdown";
import { gfmFromMarkdown } from "mdast-util-gfm";
import { gfm } from "micromark-extension-gfm";

import type { MdBlock } from "./markdown-tree.ts";
import type { MathSpan } from "../math/rich-math-scan.ts";

export type MdastRoot = ReturnType<typeof fromMarkdown>;

export type MdastNode = MdastRoot["children"][number];

export type MdastOf<K extends MdastNode["type"]> = Extract<MdastNode, { type: K }>;

/* one parse's shared facts */
export type ParseContext = {
  math: readonly MathSpan[];
  /* the code node still typing; stays source */
  openCode: MdastNode | null;
  /* footnote ids in order of first reference */
  notes: string[];
  definitions: Map<string, MdBlock[]>;
};

export function parseRoot(source: string): MdastRoot {
  return fromMarkdown(source, { extensions: [gfm()], mdastExtensions: [gfmFromMarkdown()] });
}
