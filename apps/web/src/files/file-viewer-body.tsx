import {
  Fragment,
  useEffect,
  useMemo,
  useRef,
  type ReactElement,
  type Ref,
  type RefObject,
} from "react";

import type { FileText } from "../contract/workspace/folder-files-contract.ts";
import { CodeLines } from "../markdown/code/markdown-code-view.tsx";
import type { CodeLine } from "../markdown/parse/markdown-tree.ts";
import { plainLines } from "../markdown/code/markdown-highlight.ts";
import { fileLanguage } from "./file-items.ts";
import { hitRange, hitSeparators, lineNote, type HitRange } from "./file-viewer-lines.ts";
import { shouldVirtualise } from "./file-virtual-math.ts";
import { VirtualLines } from "./file-viewer-virtual-lines.tsx";
import { isPlainText, lineCountOf, splitAtLines } from "./file-viewer-plain.ts";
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

function plainContent(text: string, range: HitRange | null, mark: Ref<HTMLElement>): ReactElement {
  if (range === null) {
    return <>{text}</>;
  }

  const { before, hit, after } = splitAtLines(text, range);

  return (
    <>
      {before}
      <span className="file-hit" ref={mark}>
        {hit}
      </span>
      {after}
    </>
  );
}

function toneContent(
  lines: readonly CodeLine[],
  range: HitRange | null,
  mark: Ref<HTMLElement>,
): ReactElement {
  if (range === null) {
    return <CodeLines lines={lines} />;
  }

  const gaps = hitSeparators(lines.length, range);

  return (
    <Fragment>
      <CodeLines lines={lines.slice(0, range.first)} />
      {gaps.before && "\n"}
      <span className="file-hit" ref={mark}>
        <CodeLines lines={lines.slice(range.first, range.last + 1)} />
      </span>
      {gaps.after && "\n"}
      <CodeLines lines={lines.slice(range.last + 1)} />
    </Fragment>
  );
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
  const rows = useMemo(
    () => (virtual ? (tones ?? plainLines(file.text)) : null),
    [virtual, tones, file.text],
  );
  const note = lineNote(line, total, file.truncated);

  return (
    <>
      <TruncationNote file={file} />
      {note !== null && (
        <p className="panel-muted file-viewer-note" role="status">
          {note}
        </p>
      )}
      <figure className="md-code file-viewer-code" ref={box}>
        {rows !== null ? (
          <VirtualLines lines={rows} range={range} scroller={box} />
        ) : (
          <pre className="md-code-pre">
            <code>
              {tones === null
                ? plainContent(file.text, range, mark)
                : toneContent(tones, range, mark)}
            </code>
          </pre>
        )}
      </figure>
    </>
  );
}
