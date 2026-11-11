import {
  useEffect,
  useRef,
  useState,
  type KeyboardEvent,
  type ReactElement,
  type ReactNode,
} from "react";

import { keptIndex, positionLabel, stepIndex } from "./diff-find-match.ts";
import {
  clearRanges,
  collectRanges,
  MAX_MATCHES,
  paintRanges,
  type FindMatch,
} from "./diff-find-paint.ts";

function reveal(match: FindMatch | undefined): void {
  match?.range.startContainer.parentElement?.scrollIntoView({ block: "center" });
}

function sameKey(left: FindMatch, right: FindMatch): boolean {
  return left.key === right.key;
}

/* searches the lines the sibling files have mounted */
export function DiffFindBar(props: { rendered: object; children?: ReactNode }): ReactElement {
  const bar = useRef<HTMLDivElement>(null);
  const ranges = useRef<FindMatch[]>([]);
  const [query, setQuery] = useState("");
  const [state, setState] = useState({ count: 0, current: -1 });

  useEffect(() => clearRanges, []);

  function recollect(root: Element, text: string): void {
    const before = ranges.current[state.current];

    ranges.current = collectRanges(root, text);

    const current = keptIndex(before, ranges.current, sameKey);

    setState({ count: ranges.current.length, current });
    paintRanges(ranges.current, current);
  }

  /* runs after the commit that changed the lines */
  useEffect(() => {
    const root = bar.current?.parentElement ?? null;

    if (query === "" || root === null) {
      return;
    }

    recollect(root, query);
    /* oxlint-disable-next-line react-hooks/exhaustive-deps, react/exhaustive-effect-dependencies -- rerun when lines change */
  }, [props.rendered, query]);

  /* bodies that load after the search was typed */
  useEffect(() => {
    const root = bar.current?.parentElement ?? null;
    let frame = 0;

    if (query === "" || root === null) {
      return;
    }

    const watcher = new MutationObserver((records) => {
      if (records.every((record) => bar.current?.contains(record.target))) {
        return;
      }

      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(() => recollect(root, query));
    });

    watcher.observe(root, { childList: true, subtree: true });

    return () => {
      watcher.disconnect();
      cancelAnimationFrame(frame);
    };
    /* oxlint-disable-next-line react-hooks/exhaustive-deps, react/exhaustive-effect-dependencies -- rerun per step */
  }, [query, state.current]);

  function search(next: string): void {
    const root = bar.current?.parentElement ?? null;

    ranges.current = root === null ? [] : collectRanges(root, next);

    const current = stepIndex(-1, ranges.current.length, 1);

    setQuery(next);
    setState({ count: ranges.current.length, current });
    paintRanges(ranges.current, current);
    reveal(ranges.current[current]);
  }

  function step(direction: 1 | -1): void {
    const current = stepIndex(state.current, ranges.current.length, direction);

    setState({ count: ranges.current.length, current });
    paintRanges(ranges.current, current);
    reveal(ranges.current[current]);
  }

  function onKeyDown(event: KeyboardEvent): void {
    if (event.key === "Enter") {
      event.preventDefault();
      step(event.shiftKey ? -1 : 1);
    }

    if (event.key === "Escape" && query !== "") {
      event.preventDefault();
      search("");
    }
  }

  const capped = state.count >= MAX_MATCHES;

  return (
    <div ref={bar} className="diff-find" role="search">
      <input
        type="search"
        className="input"
        aria-label="Search in diff"
        placeholder="Search in diff"
        value={query}
        onChange={(event) => search(event.target.value)}
        onKeyDown={onKeyDown}
      />
      <span className="diff-find-count tabular" aria-live="polite">
        {positionLabel(state.current, state.count, query)}
        {capped ? "+" : ""}
      </span>
      <span className="diff-find-step">
        <button
          type="button"
          className="button"
          aria-label="Previous match"
          disabled={state.count === 0}
          onClick={() => step(-1)}
        >
          Previous
        </button>
        <button
          type="button"
          className="button"
          aria-label="Next match"
          disabled={state.count === 0}
          onClick={() => step(1)}
        >
          Next
        </button>
      </span>
      {props.children}
    </div>
  );
}
