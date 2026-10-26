import { Fragment, useEffect, useMemo, useRef, type ReactElement, type RefObject } from "react";

import type { FileText } from "../contract/folder-files-contract.ts";
import { CodeLines } from "../markdown/markdown-code-view.tsx";
import { highlightLines } from "../markdown/markdown-highlight.ts";
import { fileLanguage } from "./file-items.ts";
import { hitRange, hitSeparators, lineNote } from "./file-viewer-lines.ts";

/* centre the hit once the dialog has its size */
function useScrollToHit(hit: boolean): {
  box: RefObject<HTMLElement | null>;
  mark: RefObject<HTMLElement | null>;
} {
  const box = useRef<HTMLElement | null>(null);
  const mark = useRef<HTMLElement | null>(null);

  useEffect(() => {
    if (!hit) {
      return;
    }

    const frame = requestAnimationFrame(() => {
      const outer = box.current?.getBoundingClientRect();
      const inner = mark.current?.getBoundingClientRect();

      if (box.current && outer && inner) {
        box.current.scrollTop += inner.top - outer.top - (outer.height - inner.height) / 2;
      }
    });

    return () => cancelAnimationFrame(frame);
  }, [hit]);

  return { box, mark };
}

export function FileBody(props: {
  file: FileText;
  line: number | null;
  endLine: number | null;
}): ReactElement {
  const { file, line, endLine } = props;
  const lines = useMemo(
    () => highlightLines(file.text, fileLanguage(file.path)),
    [file.text, file.path],
  );
  const range = hitRange(lines.length, line, endLine);
  const { box, mark } = useScrollToHit(range !== null);
  const note = lineNote(line, lines.length, file.truncated);
  const gaps = range === null ? null : hitSeparators(lines.length, range);

  return (
    <>
      {file.truncated && (
        <p className="panel-muted file-viewer-note">
          Showing the first {file.text.length.toLocaleString()} of {file.size.toLocaleString()}{" "}
          bytes.
        </p>
      )}
      {note !== null && (
        <p className="panel-muted file-viewer-note" role="status">
          {note}
        </p>
      )}
      <figure className="md-code file-viewer-code" ref={box}>
        <pre className="md-code-pre">
          <code>
            {range === null ? (
              <CodeLines lines={lines} />
            ) : (
              <Fragment>
                <CodeLines lines={lines.slice(0, range.first)} />
                {gaps?.before && "\n"}
                <span className="file-hit" ref={mark}>
                  <CodeLines lines={lines.slice(range.first, range.last + 1)} />
                </span>
                {gaps?.after && "\n"}
                <CodeLines lines={lines.slice(range.last + 1)} />
              </Fragment>
            )}
          </code>
        </pre>
      </figure>
    </>
  );
}
