import type { ReactElement } from "react";

import { FileLink } from "../../file-links/file-link.tsx";
import type { FileRef } from "../../file-links/file-link-scan.ts";
import type { CodeLine } from "../../markdown/parse/markdown-tree.ts";
import type { PatchLine } from "../diff-patch.ts";

/* text nodes only; spans carry the tone class */
export function ToneText(props: { line: PatchLine; tones: CodeLine | undefined }): ReactElement {
  const { line, tones } = props;

  if (!tones || line.kind === "hunk" || line.kind === "meta") {
    return <>{line.text}</>;
  }

  return (
    <>
      {tones.map((span, at) =>
        span.tone === null ? (
          span.text
        ) : (
          <span key={at} className={span.tone}>
            {span.text}
          </span>
        ),
      )}
    </>
  );
}

export function LineNumber(props: {
  value: number | null;
  file: FileRef | null;
  target?: number | null;
}): ReactElement {
  const { value, file } = props;
  const line = props.target === undefined ? value : props.target;

  return (
    <span className="diff-no tabular" role="cell">
      {file && value !== null ? (
        <FileLink fileRef={{ ...file, line }} className="diff-no-link">
          {value}
        </FileLink>
      ) : (
        (value ?? "")
      )}
    </span>
  );
}

export function AddButton(props: { line: PatchLine; onPick(): void }): ReactElement {
  const { line } = props;

  return (
    <span className="diff-comment-cell" role="cell">
      {line.kind !== "hunk" && line.kind !== "meta" && (
        <button
          type="button"
          className="diff-comment-add"
          aria-label={`Comment on line ${line.newNo ?? line.oldNo}`}
          onClick={props.onPick}
        >
          +
        </button>
      )}
    </span>
  );
}

export function KindNote(props: { kind: PatchLine["kind"] }): ReactElement | null {
  if (props.kind === "add") {
    return <span className="visually-hidden">added: </span>;
  }

  return props.kind === "del" ? <span className="visually-hidden">removed: </span> : null;
}
