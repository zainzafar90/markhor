import { useDeferredValue, useMemo, type ReactElement } from "react";

import { capRows, compactRows, diffLines, MAX_SHOWN_ROWS } from "./file-editor-diff.ts";

const CONTEXT_LINES = 3;

const SIGN = { same: " ", add: "+", del: "-" } as const;

export function FileEditorCompare(props: { disk: string; mine: string }): ReactElement {
  const disk = useDeferredValue(props.disk);
  const mine = useDeferredValue(props.mine);
  const all = useMemo(() => compactRows(diffLines(disk, mine), CONTEXT_LINES), [disk, mine]);
  const { shown: rows, hidden } = useMemo(() => capRows(all, MAX_SHOWN_ROWS), [all]);

  if (rows.every((row) => row.kind === "skip")) {
    return <p className="panel-muted file-viewer-note">Your text matches the file on disk.</p>;
  }

  return (
    <figure className="fe-compare" aria-label="Disk against your text">
      <pre>
        {rows.map((row, at) =>
          row.kind === "skip" ? (
            <div key={at} className="fe-diff-skip">
              {row.count.toLocaleString()} unchanged lines
            </div>
          ) : (
            <div key={at} className="fe-diff-row" data-kind={row.kind}>
              {SIGN[row.kind]} {row.text}
            </div>
          ),
        )}
        {hidden > 0 && (
          <div className="fe-diff-skip">{hidden.toLocaleString()} more rows not shown</div>
        )}
      </pre>
    </figure>
  );
}
