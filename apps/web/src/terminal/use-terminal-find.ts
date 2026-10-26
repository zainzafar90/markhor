import { useState, type RefObject } from "react";

import { findMatches, stepMatch, type Match } from "./terminal-find.ts";
import type { TerminalScreen } from "./terminal-xterm.ts";

export type TerminalFind = {
  open: boolean;
  query: string;
  matches: readonly Match[];
  current: number | null;
  show(): void;
  hide(): void;
  search(query: string): void;
  step(direction: 1 | -1): void;
};

/* searches the kept lines on demand; nothing runs while closed */
export function useTerminalFind(screenRef: RefObject<TerminalScreen | null>): TerminalFind {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const [matches, setMatches] = useState<readonly Match[]>([]);
  const [current, setCurrent] = useState<number | null>(null);

  function pick(list: readonly Match[], at: number | null): void {
    const match = at === null ? undefined : list[at];

    setCurrent(at);

    if (match) {
      screenRef.current?.select(match);
    }
  }

  return {
    open,
    query,
    matches,
    current,
    show: () => setOpen(true),
    hide() {
      setOpen(false);
      screenRef.current?.focus();
    },
    search(next) {
      const found = findMatches(screenRef.current?.bufferLines() ?? [], next);

      setQuery(next);
      setMatches(found);
      pick(found, stepMatch(found.length, null, 1));
    },
    step(direction) {
      pick(matches, stepMatch(matches.length, current, direction));
    },
  };
}
