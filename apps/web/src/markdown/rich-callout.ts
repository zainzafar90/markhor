import type { MdastNode, MdastOf } from "./markdown-parse-context.ts";
import type { CalloutVariant } from "./markdown-tree.ts";

const MARKER = /^\[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\][ \t]*(?:\r?\n|$)/i;

export type Callout = { variant: CalloutVariant; children: MdastNode[] };

const VARIANTS: ReadonlyMap<string, CalloutVariant> = new Map([
  ["note", "note"],
  ["tip", "tip"],
  ["important", "important"],
  ["warning", "warning"],
  ["caution", "caution"],
]);

function variantOf(name: string): CalloutVariant | null {
  return VARIANTS.get(name.toLowerCase()) ?? null;
}

/* GitHub form: the marker alone on the quote's first line */
export function calloutOf(quote: MdastOf<"blockquote">): Callout | null {
  const first = quote.children[0];
  const text = first?.type === "paragraph" ? first.children[0] : undefined;

  if (first?.type !== "paragraph" || text?.type !== "text") {
    return null;
  }

  const match = MARKER.exec(text.value);
  const variant = match?.[1] === undefined ? null : variantOf(match[1]);

  if (match === null || variant === null) {
    return null;
  }

  const rest = text.value.slice(match[0].length);
  const inner = [...(rest === "" ? [] : [{ ...text, value: rest }]), ...first.children.slice(1)];
  const lead: MdastNode[] = inner.length === 0 ? [] : [{ ...first, children: inner }];

  return { variant, children: [...lead, ...quote.children.slice(1)] };
}
