import { useEffect, useState } from "react";

import { splitMatches, type Span } from "./project-search-highlight.ts";
import { highlightClient } from "./project-search-highlight-spawn.ts";
import type { ParsedQuery } from "./project-search-queries.ts";

type Done = { text: string; query: ParsedQuery; spans: Span[] };

/* plain text and literals are linear; a regex runs in the worker */
export function useSearchSpans(text: string, query: ParsedQuery): Span[] {
  const [done, setDone] = useState<Done | null>(null);

  useEffect(() => {
    if (!query.regex) {
      return;
    }

    let live = true;

    void highlightClient()
      .spans(text, query)
      .then((spans) => {
        if (live && spans !== null) {
          setDone({ text, query, spans });
        }
      });

    return () => {
      live = false;
    };
  }, [text, query]);

  if (!query.regex) {
    return splitMatches(text, query);
  }

  return done?.text === text && done.query === query ? done.spans : [{ text, match: false }];
}
