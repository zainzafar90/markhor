import { memo, useEffect, useMemo, useState, type ReactElement } from "react";

import { highlightLines } from "../markdown/code/markdown-highlight.ts";
import type { CodeLine } from "../markdown/parse/markdown-tree.ts";
import { sameSpans } from "./file-editor-spans.ts";

/* colours past this size lag keys */
export const RICH_LIMIT_CHARS = 60_000;

/* highlighting waits for a typing pause */
const SETTLE_MS = 150;

function useSettled(value: string): string {
  const [settled, setSettled] = useState(value);

  useEffect(() => {
    if (settled === value) {
      return;
    }

    const timer = window.setTimeout(() => setSettled(value), SETTLE_MS);

    return () => window.clearTimeout(timer);
  }, [value, settled]);

  return settled;
}

function sameText(spans: CodeLine | undefined, text: string): spans is CodeLine {
  return spans !== undefined && spans.map((span) => span.text).join("") === text;
}

type LineProps = { text: string; spans: CodeLine | null };

function LineView(props: LineProps): ReactElement {
  const { text, spans } = props;

  return (
    <div className="fe-line">
      {spans === null
        ? text || "​"
        : spans.map((span, at) =>
            span.tone === null ? (
              span.text
            ) : (
              <span key={at} className={span.tone}>
                {span.text}
              </span>
            ),
          )}
      {spans?.length === 0 && "​"}
    </div>
  );
}

const Line = memo(
  LineView,
  (before, after) => before.text === after.text && sameSpans(before.spans, after.spans),
);

export function FileEditorOverlay(props: {
  value: string;
  language: string | null;
  onInner(element: HTMLDivElement | null): void;
}): ReactElement {
  const { value, language, onInner } = props;
  const deferred = useSettled(value);
  const tones = useMemo(() => highlightLines(deferred, language), [deferred, language]);
  const lines = value.split("\n");

  return (
    <div className="fe-overlay" aria-hidden="true">
      <div className="fe-overlay-inner" ref={onInner}>
        {lines.map((text, at) => (
          <Line
            key={at}
            text={text}
            spans={sameText(tones[at], text) ? (tones[at] ?? null) : null}
          />
        ))}
      </div>
    </div>
  );
}
