import type { InlineScan } from "./markdown-mend-marks.ts";

export type UrlEnd = { kind: "closed"; at: number } | { kind: "typing" } | { kind: "not_url" };

const SPACE = /\s/;

/* URLs hold no spaces; budget bounds rescans */
export function urlEnd(scan: InlineScan, text: string, from: number): UrlEnd {
  let depth = 0;

  for (let at = from; at < text.length; at += 1) {
    const char = text.charAt(at);

    scan.urlBudget -= 1;

    if (SPACE.test(char) || scan.urlBudget < 0) {
      return { kind: "not_url" };
    }

    if (char === "(") {
      depth += 1;
    } else if (char === ")" && depth === 0) {
      return { kind: "closed", at };
    } else if (char === ")") {
      depth -= 1;
    }
  }

  return { kind: "typing" };
}
