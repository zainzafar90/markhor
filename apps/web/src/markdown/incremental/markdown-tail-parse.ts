import { parseRoot, type ParseContext } from "../parse/markdown-parse-context.ts";
import { mendedDocument } from "../parse/markdown-parse.ts";
import { scanMath } from "../math/rich-math-scan.ts";
import { freezeOf } from "./markdown-tail-freeze.ts";
import type { TailBase, TailResult } from "./markdown-tail-types.ts";

type TailOptions = { singleDollar: boolean };

/* streams only: parses text after frozen blocks */
export function parseTail(source: string, options: TailOptions, base: TailBase): TailResult {
  const { singleDollar } = options;
  const scanned = scanMath(source, { singleDollar, used: base.spans });
  const root = parseRoot(scanned.text);
  const context: ParseContext = {
    math: scanned.spans,
    openCode: null,
    notes: [],
    definitions: new Map(),
  };
  const shown = mendedDocument(root, scanned.text, context, base.fence);

  return {
    doc: { ...shown, omitted: 0 },
    freeze: freezeOf(root, scanned, source, base.spans, singleDollar),
  };
}
