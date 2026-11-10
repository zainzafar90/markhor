import { useMemo, type ReactElement } from "react";

import type { FileText } from "../../contract/workspace/folder-files-contract.ts";
import { MarkdownText } from "../../markdown/blocks/markdown-text.tsx";
import { TruncationNote } from "../file-viewer-body.tsx";
import { mapNotebook, type NotebookCell, type NotebookOutput } from "./preview-notebook-map.ts";
import "./file-preview.css";

function Output(props: { output: NotebookOutput }): ReactElement {
  const { output } = props;

  if (output.kind === "image") {
    return (
      <img
        className="file-nb-img"
        src={output.src}
        alt="Notebook output"
        decoding="async"
        referrerPolicy="no-referrer"
      />
    );
  }

  return <pre className="file-nb-out">{output.text}</pre>;
}

function Cell(props: { cell: NotebookCell; slot: string }): ReactElement {
  const { cell } = props;

  return (
    <div className="file-nb-cell">
      {cell.kind === "markdown" ? (
        <MarkdownText slot={props.slot} text={cell.source} streaming={false} />
      ) : (
        <pre className="file-nb-code">
          {cell.count !== null && `[${cell.count}] `}
          {cell.source}
        </pre>
      )}
      {cell.outputs.map((output, index) => (
        <Output key={index} output={output} />
      ))}
    </div>
  );
}

export function FileNotebookView(props: { file: FileText }): ReactElement {
  const { file } = props;
  const result = useMemo(() => mapNotebook(file.text), [file.text]);

  if (file.truncated) {
    return (
      <p className="form-error" role="alert">
        This notebook is too large to preview. Use Source to read the start of it.
      </p>
    );
  }

  if (result.kind === "error") {
    return (
      <p className="form-error" role="alert">
        {result.message}
      </p>
    );
  }

  const { cells, moreCells } = result.notebook;

  return (
    <>
      <TruncationNote file={file} />
      {moreCells > 0 && (
        <p className="panel-muted file-viewer-note">
          {`Showing the first ${cells.length} cells; ${moreCells.toLocaleString()} more are not shown.`}
        </p>
      )}
      <div
        className="file-preview-scroll file-nb"
        role="region"
        aria-label={`Notebook ${file.path}`}
        tabIndex={0}
      >
        {cells.map((cell, index) => (
          <Cell key={index} cell={cell} slot={`nb:${file.path}:${index}`} />
        ))}
      </div>
    </>
  );
}
