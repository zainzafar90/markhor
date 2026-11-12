import { blocks } from "./markdown-parse-block.ts";
import {
  parseRoot,
  type MdastNode,
  type MdastRoot,
  type ParseContext,
} from "./markdown-parse-context.ts";
import { MAX_DEPTH } from "./markdown-parse-inline.ts";
import { MAX_SOURCE_CHARS } from "./markdown-limits.ts";
import { leafPath } from "./markdown-fence-container.ts";
import { leafFence, mendSource } from "../streaming/markdown-mend.ts";
import type { CodeFence, MdBlock, MdDocument } from "./markdown-tree.ts";
import { scanMath } from "../math/rich-math-scan.ts";

export { MAX_DEPTH };

export { MAX_SOURCE_CHARS };

type ParseOptions = { singleDollar?: boolean };

export type Shown = Pick<MdDocument, "blocks" | "fence">;

/* open fence stays source until it closes */
function openCode(root: MdastRoot, fence: CodeFence | null, streaming: boolean): MdastNode | null {
  const leaf = leafPath(root).at(-1);

  if (!streaming || fence === null || fence.closed || leaf?.type !== "code") {
    return null;
  }

  return leaf;
}

function withFootnotes(shown: MdBlock[], context: ParseContext): MdBlock[] {
  const items = context.notes.flatMap((id, index) => {
    const children = context.definitions.get(id);

    return children === undefined ? [] : [{ number: index + 1, id, children }];
  });

  return items.length === 0 ? shown : [...shown, { kind: "footnotes", items }];
}

/* a lone tail node inherits the frozen fence */
function fenceBefore(
  root: MdastRoot,
  source: string,
  previous: CodeFence | null,
): CodeFence | null {
  return root.children.length === 0 ? previous : leafFence(root, source);
}

/* previous: fence before a tail parse */
export function mendedDocument(
  root: MdastRoot,
  source: string,
  context: ParseContext,
  previous: CodeFence | null = null,
): Shown {
  const fence = leafFence(root, source);
  const mended = mendSource(root, source);

  if (mended === null) {
    context.openCode = openCode(root, fence, true);

    return { blocks: blocks(root.children, context, 0), fence };
  }

  /* references resolve against the whole text */
  const whole = root.children.some((node) => node.type === "definition");
  const text = whole ? source.slice(0, mended.start) + mended.text : mended.text;
  const before = whole ? [] : root.children.slice(0, -1);
  const reparsed = parseRoot(text);
  const last =
    reparsed.children.length > 0
      ? leafFence(reparsed, text)
      : fenceBefore({ ...root, children: before }, source.slice(0, mended.start), previous);
  /* only the unmended text shows a hidden closer */
  const shown = fence !== null && fence.partial > 0 ? fence : last;

  context.openCode = openCode(reparsed, fence, true);

  return {
    blocks: [...blocks(before, context, 0), ...blocks(reparsed.children, context, 0)],
    fence: shown,
  };
}

/* pure; mends only while the block streams */
export function parseMarkdown(
  source: string,
  streaming: boolean,
  options: ParseOptions = {},
): MdDocument {
  const kept = source.slice(0, MAX_SOURCE_CHARS);
  const scanned = scanMath(kept, { singleDollar: options.singleDollar === true });
  const root = parseRoot(scanned.text);
  const omitted = source.length - kept.length;
  const context: ParseContext = {
    math: scanned.spans,
    openCode: null,
    notes: [],
    definitions: new Map(),
  };

  if (!streaming) {
    const fence = leafFence(root, scanned.text);

    return { blocks: withFootnotes(blocks(root.children, context, 0), context), omitted, fence };
  }

  const shown = mendedDocument(root, scanned.text, context);

  return { ...shown, blocks: withFootnotes(shown.blocks, context), omitted };
}
