import { useMemo, type MouseEvent, type ReactElement } from "react";

import { scanFileRefs, type FileIndex, type FileRef } from "../file-links/file-link-scan.ts";
import { linkSegments } from "./project-search-highlight.ts";
import type { ParsedQuery } from "./project-search-queries.ts";
import { useSearchSpans } from "./use-project-search-spans.ts";
import "../styles/file-links.css";

type LineProps = {
  text: string;
  query: ParsedQuery;
  /* null until the chat's file list has loaded */
  files: FileIndex | null;
  onLink(ref: FileRef): void;
};

/* the query that found it marks the line */
export function ProjectSearchLine(props: LineProps): ReactElement {
  const spans = useSearchSpans(props.text, props.query);
  const { files, text } = props;
  const parts = useMemo(() => (files === null ? [] : scanFileRefs(text, files)), [files, text]);

  return (
    <>
      {linkSegments(spans, parts).map((segment, index) => {
        const inner = segment.match ? (
          <mark className="search-mark">{segment.text}</mark>
        ) : (
          segment.text
        );
        const { ref } = segment;

        if (ref === null) {
          return <span key={index}>{inner}</span>;
        }

        return (
          <button
            key={index}
            type="button"
            className="file-link"
            tabIndex={-1}
            title={ref.line === null ? `Open ${ref.path}` : `Open ${ref.path}, line ${ref.line}`}
            onMouseDown={(event) => event.preventDefault()}
            onClick={(event: MouseEvent) => {
              event.stopPropagation();
              props.onLink(ref);
            }}
          >
            {inner}
          </button>
        );
      })}
    </>
  );
}
