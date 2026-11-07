import { useEffect, useMemo, useState } from "react";

import type { CodeLine } from "../markdown/parse/markdown-tree.ts";
import {
  cachedLines,
  createWarnOnce,
  highlightCache,
  highlightKey,
  linesFor,
} from "./highlight-cache.ts";
import { highlightInWorker } from "./highlight-client.ts";

const warnOnce = createWarnOnce((message, cause) => console.warn(message, cause));

type Held = { key: string; text: string; lines: CodeLine[] };

export function useHighlightedLines(
  path: string,
  text: string,
  language: string | null,
  enabled: boolean,
): CodeLine[] | null {
  const key = useMemo(
    () => (enabled ? highlightKey(path, language, text) : ""),
    [enabled, path, language, text],
  );
  const [held, setHeld] = useState<Held | null>(null);

  useEffect(() => {
    if (!enabled) {
      return;
    }

    const cached = cachedLines(key, text);

    /* plain text paints first; tones follow next frame */
    if (cached !== undefined) {
      const frame = requestAnimationFrame(() => setHeld({ key, text, lines: cached }));

      return () => cancelAnimationFrame(frame);
    }

    let live = true;

    highlightInWorker(text, language).then((lines) => {
      highlightCache.set(key, { text, lines });

      if (live) {
        setHeld({ key, text, lines });
      }
    }, warnOnce);

    return () => {
      live = false;
    };
  }, [enabled, key, text, language]);

  return enabled ? linesFor(key, text, held) : null;
}
