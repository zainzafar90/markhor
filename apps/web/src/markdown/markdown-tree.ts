/* plain JSON: it crosses the worker boundary */
export type MdInline =
  | { kind: "text"; text: string }
  | { kind: "emphasis"; children: MdInline[] }
  | { kind: "strong"; children: MdInline[] }
  | { kind: "delete"; children: MdInline[] }
  | { kind: "inline_code"; text: string }
  | { kind: "link"; href: string; children: MdInline[] }
  | { kind: "image"; href: string | null; alt: string }
  | { kind: "local_image"; path: string; alt: string }
  | { kind: "data_image"; href: string; alt: string }
  | { kind: "math"; tex: string; display: boolean }
  | { kind: "html_tag"; tag: HtmlTag; children: MdInline[] }
  | { kind: "footnote_ref"; number: number; id: string }
  | { kind: "break" };

/* the only inline HTML that renders */
export type HtmlTag = "kbd" | "sub" | "sup";

export type CalloutVariant = "note" | "tip" | "important" | "warning" | "caution";

export type Footnote = { number: number; id: string; children: MdBlock[] };

export type CodeSpan = { tone: string | null; text: string };

export type CodeLine = CodeSpan[];

export type TaskState = "none" | "checked" | "unchecked";

export type TableAlign = "left" | "right" | "center" | null;

export type MdListItem = { kind: "list_item"; task: TaskState; children: MdBlock[] };

export type MdBlock =
  | { kind: "paragraph"; children: MdInline[] }
  | { kind: "heading"; depth: 1 | 2 | 3 | 4 | 5 | 6; children: MdInline[] }
  | { kind: "list"; ordered: boolean; start: number | null; items: MdListItem[] }
  | { kind: "blockquote"; children: MdBlock[] }
  | { kind: "code"; language: string | null; lines: CodeLine[]; title?: string }
  | { kind: "diagram"; source: string }
  | { kind: "math"; tex: string }
  | { kind: "callout"; variant: CalloutVariant; children: MdBlock[] }
  | { kind: "details"; summary: MdInline[]; children: MdBlock[] }
  | { kind: "footnotes"; items: Footnote[] }
  | { kind: "table"; align: TableAlign[]; head: MdInline[][]; rows: MdInline[][][] }
  | { kind: "thematic_break" };

/* what each line repeats before its content */
export type ContainerMark = { kind: "quote" } | { kind: "indent"; width: number };

/* partial: half-typed closer length, 0 if none */
export type CodeFence = {
  char: "`" | "~";
  length: number;
  closed: boolean;
  partial: number;
  container: ContainerMark[];
};

/* omitted counts characters dropped by the size limit */
export type MdDocument = { blocks: MdBlock[]; omitted: number; fence: CodeFence | null };

export function codeText(lines: readonly CodeLine[]): string {
  return lines.map((line) => line.map((span) => span.text).join("")).join("\n");
}
