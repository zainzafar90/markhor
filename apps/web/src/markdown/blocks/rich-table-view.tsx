import { useRef, useState, type ReactElement } from "react";

import { Inlines } from "./markdown-inline-view.tsx";
import type { MdBlock, MdInline, TableAlign } from "../parse/markdown-tree.ts";
import { LazyTableTools } from "../rich/rich-lazy-views.tsx";

function alignClass(align: TableAlign | undefined): string | undefined {
  return align ? `md-align-${align}` : undefined;
}

export function TableView(props: { block: Extract<MdBlock, { kind: "table" }> }): ReactElement {
  const { block } = props;
  const { align, head, rows } = block;
  const wrap = useRef<HTMLDivElement>(null);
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
        <LazyTableTools block={block} wrap={wrap} fit={fit} onFit={setFit} />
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
