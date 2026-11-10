import { useMemo, type ReactElement } from "react";

import type { FileText } from "../../contract/workspace/folder-files-contract.ts";
import { TruncationNote } from "../file-viewer-body.tsx";
import { delimiterFor, parseDelimited } from "./preview-csv-parse.ts";
import "./file-preview.css";

const LIMITS = { maxRows: 500, maxColumns: 50 };
const CELL_CHARS = 500;

function limitNote(rows: number, moreRows: boolean, moreColumns: boolean): string | null {
  const parts = [
    moreRows ? `showing the first ${rows.toLocaleString()} rows` : null,
    moreColumns ? `showing the first ${LIMITS.maxColumns} columns` : null,
  ].filter((part) => part !== null);

  return parts.length === 0 ? null : `${parts.join(", ")}.`;
}

export function FileCsvView(props: { file: FileText }): ReactElement {
  const { file } = props;
  const table = useMemo(
    () => parseDelimited(file.text, delimiterFor(file.path), LIMITS),
    [file.text, file.path],
  );
  const [head, ...body] = table.rows;
  const note = limitNote(table.rows.length, table.moreRows, table.moreColumns);

  if (head === undefined) {
    return <p className="panel-muted file-viewer-note">This file has no rows.</p>;
  }

  return (
    <>
      <TruncationNote file={file} />
      {note !== null && <p className="panel-muted file-viewer-note">{`Large table: ${note}`}</p>}
      <div
        className="file-preview-scroll"
        role="region"
        aria-label={`Table of ${file.path}`}
        tabIndex={0}
      >
        <table className="file-csv">
          <thead>
            <tr>
              {head.map((cell, column) => (
                <th key={column} scope="col" title={cell}>
                  {cell.slice(0, CELL_CHARS)}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {body.map((row, index) => (
              <tr key={index}>
                {row.map((cell, column) => (
                  <td key={column} title={cell.slice(0, CELL_CHARS)}>
                    {cell.slice(0, CELL_CHARS)}
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </>
  );
}
