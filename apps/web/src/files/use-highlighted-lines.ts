import { useEffect, useMemo, useState } from "react";

import type { CodeLine } from "../markdown/parse/markdown-tree.ts";
import { createWarnOnce, highlightCache, highlightKey, linesFor } from "./highlight-cache.ts";
import { highlightInWorker } from "./highlight-client.ts";

const warnOnce = createWarnOnce((message, cause) => console.warn(message, cause));

export function useHighlightedLines(
  path: string,
  text: string,
  language: string | null,
  enabled: boolean,
): CodeLine[] | null {
  const key = useMemo(() => highlightKey(path, language, text), [path, language, text]);
  const [held, setHeld] = useState<{ key: string; lines: CodeLine[] } | null>(null);

  useEffect(() => {
    if (!enabled) {
      return;
    }

    const cached = highlightCache.get(key);

    /* plain text paints first; tones follow next frame */
    if (cached !== undefined) {
      const frame = requestAnimationFrame(() => setHeld({ key, lines: cached }));

      return () => cancelAnimationFrame(frame);
    }

    let live = true;

    highlightInWorker(text, language).then((lines) => {
      highlightCache.set(key, lines);

      if (live) {
        setHeld({ key, lines });
      }
    }, warnOnce);

    return () => {
      live = false;
    };
  }, [enabled, key, text, language]);

  return enabled ? linesFor(key, undefined, held) : null;
}
