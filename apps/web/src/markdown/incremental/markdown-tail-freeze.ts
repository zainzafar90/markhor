import { leafFence } from "../streaming/markdown-mend.ts";
import type { MdastRoot } from "../parse/markdown-parse-context.ts";
import { scanMath, sourceOffset } from "../math/rich-math-scan.ts";
import { isCoupled } from "./markdown-tail-guard.ts";
import type { Freeze } from "./markdown-tail-types.ts";

/* a blank line closes everything above it */
const BLANK_GAP = /^[ \t]*\n\n+$/;

const INDENT = /^[ \t]*$/;

type Scanned = ReturnType<typeof scanMath>;

type Above = MdastRoot["children"][number] | undefined;

/* list markers merge; indented code skews */
function joinsAbove(above: Above, text: string): boolean {
  const start = above?.position?.start.offset ?? 0;

  return above?.type === "list" || (above?.type === "code" && /[ \t]/.test(text.charAt(start)));
}

/* last node line, if a blank line precedes */
function boundaryOf(root: MdastRoot, text: string): { line: number; top: number } | null {
  const top = root.children.at(-1)?.position?.start.offset;
  const above = root.children.at(-2);
  const end = above?.position?.end.offset;

  if (top === undefined || end === undefined || joinsAbove(above, text)) {
    return null;
  }

  const line = text.lastIndexOf("\n", top - 1) + 1;

  return INDENT.test(text.slice(line, top)) && BLANK_GAP.test(text.slice(end, line))
    ? { line, top }
    : null;
}

/* all but the last node, if self-contained */
export function freezeOf(
  root: MdastRoot,
  scanned: Scanned,
  source: string,
  used: number,
  singleDollar: boolean,
): Freeze | null {
  const bound = boundaryOf(root, scanned.text);

  if (bound === null) {
    return null;
  }

  const offset = sourceOffset(scanned, bound.line);
  const chunk = source.slice(0, offset);
  const alone = scanMath(chunk, { singleDollar, used });

  if (alone.open || isCoupled(chunk) || alone.text !== scanned.text.slice(0, bound.line)) {
    return null;
  }

  const nodes = root.children.length - 1;
  const frozen = { ...root, children: root.children.slice(0, nodes) };

  return {
    nodes,
    offset,
    fence: leafFence(frozen, scanned.text.slice(0, bound.top)),
    spans: alone.spans.length,
  };
}
