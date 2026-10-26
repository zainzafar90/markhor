import { withSnippet } from "../composer/composer-insert.ts";

/* the draft and selection when the take began */
export type Anchor = { draft: string; start: number; end: number };

export type InsertPlan = { kind: "at-cursor" | "at-end"; text: string; caret: number };

/* spaces keep speech from gluing to words */
function gaps(before: string, after: string): { lead: string; tail: string } {
  const lead = before !== "" && !/\s$/.test(before) ? " " : "";
  const tail = after !== "" && !/^\s/.test(after) ? " " : "";

  return { lead, tail };
}

/* null leaves any selection untouched */
export function planInsert(anchor: Anchor, current: string, said: string): InsertPlan | null {
  const spoken = said.trim();

  if (spoken === "") {
    return null;
  }

  if (current !== anchor.draft) {
    const text = withSnippet(current, spoken);

    return { kind: "at-end", text, caret: text.length };
  }

  const before = current.slice(0, anchor.start);
  const after = current.slice(anchor.end);
  const { lead, tail } = gaps(before, after);
  const caret = before.length + lead.length + spoken.length;

  return { kind: "at-cursor", text: `${before}${lead}${spoken}${tail}${after}`, caret };
}
