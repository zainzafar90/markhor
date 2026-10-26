import type { MdBlock, MdInline, TableAlign } from "./markdown-tree.ts";
import { inlineMarkdown, inlinePlain } from "./rich-inline-text.ts";

type Table = Extract<MdBlock, { kind: "table" }>;

const DELIMITER: Record<"left" | "right" | "center" | "none", string> = {
  left: ":---",
  right: "---:",
  center: ":---:",
  none: "---",
};

/* leading characters a spreadsheet reads as a formula */
const FORMULA_START = /^[=+\-@\t\r]/;

const NUMBER = /^[-+]?\d[\d.,]*$/;

const NEEDS_QUOTES = /[",\n\r]|^\s|\s$/;

function delimiter(align: TableAlign | undefined): string {
  return DELIMITER[align ?? "none"];
}

function markdownRow(cells: readonly MdInline[][]): string {
  return `| ${cells.map((cell) => inlineMarkdown(cell)).join(" | ")} |`;
}

/* a GFM table that parses back to the same cells */
export function tableMarkdown(table: Table): string {
  const rule = table.head.map((_, index) => delimiter(table.align[index]));

  return [markdownRow(table.head), `| ${rule.join(" | ")} |`, ...table.rows.map(markdownRow)].join(
    "\n",
  );
}

/* an untrusted cell must not become a formula */
function safeField(text: string): string {
  return FORMULA_START.test(text) && !NUMBER.test(text) ? `'${text}` : text;
}

function csvField(cell: readonly MdInline[]): string {
  const text = safeField(inlinePlain(cell));

  return NEEDS_QUOTES.test(text) ? `"${text.replaceAll('"', '""')}"` : text;
}

export function tableCsv(table: Table): string {
  return [table.head, ...table.rows].map((row) => row.map(csvField).join(",")).join("\n");
}
