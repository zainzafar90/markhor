import { useEffect, useMemo, useRef, useState } from "react";

import { createWarnOnce } from "../../files/highlight-cache.ts";
import { highlightInWorker } from "../../files/highlight-client.ts";
import type { CodeLine } from "../../markdown/parse/markdown-tree.ts";
import { createCoalescer, mergeStaleLines, type Coalescer } from "./draft-code-lines.ts";

type Item = { text: string; language: string | null };
type Held = { item: Item; lines: CodeLine[] };

const warnOnce = createWarnOnce((message, cause) => console.warn(message, cause));

export function useDraftCodeLines(
  text: string,
  language: string | null,
  enabled: boolean,
): CodeLine[] | null {
  const [held, setHeld] = useState<Held | null>(null);
  const link = useRef<Coalescer<Item> | null>(null);

  useEffect(() => {
    const coalescer = createCoalescer<Item, CodeLine[]>(
      (item) => highlightInWorker(item.text, item.language),
      (item, lines) => setHeld({ item, lines }),
      warnOnce,
    );

    link.current = coalescer;

    return () => coalescer.stop();
  }, []);

  useEffect(() => {
    if (enabled) {
      link.current?.request({ text, language });
    }
  }, [enabled, text, language]);

  return useMemo(() => {
    if (!enabled || held === null || held.item.language !== language) {
      return null;
    }

    return held.item.text === text ? held.lines : mergeStaleLines(held.lines, text);
  }, [enabled, held, text, language]);
}
