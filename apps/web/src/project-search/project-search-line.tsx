import type { ReactElement } from "react";

import type { ParsedQuery } from "./project-search-queries.ts";
import { useSearchSpans } from "./use-project-search-spans.ts";

/* the query that found the line marks it, not the one being typed */
export function ProjectSearchLine(props: { text: string; query: ParsedQuery }): ReactElement {
  return (
    <>
      {useSearchSpans(props.text, props.query).map((span, index) =>
        span.match ? (
          <mark key={index} className="search-mark">
            {span.text}
          </mark>
        ) : (
          <span key={index}>{span.text}</span>
        ),
      )}
    </>
  );
}
