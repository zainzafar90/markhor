import { useEffect, useRef, type ReactElement, type ReactNode, type RefObject } from "react";

import type { FileText } from "../contract/workspace/folder-files-contract.ts";
import { CodeLines } from "../markdown/code/markdown-code-view.tsx";
import { fileLanguage } from "./file-items.ts";
import { lineCountOf, textSlice, withoutBreak } from "./file-line-offsets.ts";
import { hitRange, lineNote } from "./file-viewer-lines.ts";
import { shouldVirtualise } from "./file-virtual-math.ts";
import { ChunkedLines } from "./file-viewer-chunks.tsx";
import { CopyFileButton } from "./file-viewer-copy.tsx";
import { VirtualLines } from "./file-viewer-virtual-lines.tsx";
import { isPlainText } from "./file-viewer-plain.ts";
import { useHighlightedLines } from "./use-highlighted-lines.ts";

/* centre the hit after dialog sizing */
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

export function TruncationNote(props: { file: FileText }): ReactElement | null {
  const { file } = props;

  if (!file.truncated) {
    return null;
  }

  return (
    <p className="panel-muted file-viewer-note">
      Showing the first {file.text.length.toLocaleString()} of {file.size.toLocaleString()} bytes.
    </p>
  );
}

export function FileBody(props: {
  file: FileText;
  line: number | null;
  endLine: number | null;
}): ReactElement {
  const { file, line, endLine } = props;
  const language = fileLanguage(file.path);
  const plain = isPlainText(file.text, language);
  const tones = useHighlightedLines(file.path, file.text, language, !plain);
  const total = tones === null ? lineCountOf(file.text) : tones.length;
  const range = hitRange(total, line, endLine);
  const virtual = shouldVirtualise(total);
  const { box, mark } = useScrollToHit(range !== null && !virtual);
  const note = lineNote(line, total, file.truncated);

  function rowAt(index: number): ReactNode {
    return tones === null ? (
      withoutBreak(textSlice(file.text, index, index + 1))
    ) : (
      <CodeLines lines={[tones[index] ?? []]} />
    );
  }

  return (
    <>
      <TruncationNote file={file} />
      {note !== null && (
        <p className="panel-muted file-viewer-note" role="status">
          {note}
        </p>
      )}
      {virtual && <CopyFileButton text={file.text} />}
      <figure className="md-code file-viewer-code" ref={box}>
        {virtual ? (
          <VirtualLines count={total} line={rowAt} range={range} scroller={box} />
        ) : (
          <pre className="md-code-pre">
            <code>
              <ChunkedLines
                text={file.text}
                tones={tones}
                total={total}
                range={range}
                mark={mark}
              />
            </code>
          </pre>
        )}
      </figure>
    </>
  );
}
