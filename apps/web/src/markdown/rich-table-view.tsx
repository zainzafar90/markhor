import { useRef, useState, type ReactElement } from "react";

import { Inlines } from "./markdown-inline-view.tsx";
import type { MdBlock, MdInline, TableAlign } from "./markdown-tree.ts";
import { RichCopyButton } from "./rich-copy-button.tsx";
import { useClipped } from "./rich-table-clipped.ts";
import { tableCsv, tableMarkdown } from "./rich-table-text.ts";

function alignClass(align: TableAlign | undefined): string | undefined {
  return align ? `md-align-${align}` : undefined;
}

export function TableView(props: { block: Extract<MdBlock, { kind: "table" }> }): ReactElement {
  const { block } = props;
  const { align, head, rows } = block;
  const wrap = useRef<HTMLDivElement>(null);
  const clipped = useClipped(wrap);
  const [fit, setFit] = useState(false);

  function cells(row: readonly MdInline[][], Cell: "th" | "td"): ReactElement[] {
    return row.map((cell, index) => (
      <Cell key={index} className={alignClass(align[index])}>
        <Inlines nodes={cell} />
      </Cell>
    ));
  }

  return (
    <div className="md-table-block">
      <div className="md-table-head">
        <RichCopyButton label="Copy as Markdown" getText={() => tableMarkdown(block)} />
        <RichCopyButton label="Copy as CSV" getText={() => tableCsv(block)} />
        {(clipped || fit) && (
          <button
            type="button"
            className="md-code-action"
            aria-pressed={fit}
            onClick={() => setFit(!fit)}
          >
            Wrap
          </button>
        )}
      </div>
      <div className="md-table-wrap" ref={wrap}>
        <table className={fit ? "md-table md-table-fit" : "md-table"}>
          <thead>
            <tr>{cells(head, "th")}</tr>
          </thead>
          <tbody>
            {rows.map((row, index) => (
              <tr key={index}>{cells(row, "td")}</tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}
