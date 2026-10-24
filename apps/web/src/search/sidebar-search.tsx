import {
  lazy,
  Suspense,
  useEffect,
  useId,
  useRef,
  useState,
  type KeyboardEvent,
  type ReactElement,
  type ReactNode,
} from "react";

import type { SearchHit } from "../contract/search-contract.ts";
import { useSearch } from "./use-search.ts";

const SearchResults = lazy(() =>
  import("./search-results.tsx").then((module) => ({ default: module.SearchResults })),
);

const IS_MAC = /Mac|iPhone|iPad/.test(globalThis.navigator?.userAgent ?? "");

export type SidebarSearchProps = {
  focusRequest: number;
  onOpenHit(hit: SearchHit): void;
  children: ReactNode;
};

/* results replace the list while a query is typed */
export function SidebarSearch(props: SidebarSearchProps): ReactElement {
  const search = useSearch();
  const [text, setText] = useState("");
  const [active, setActive] = useState(0);
  const input = useRef<HTMLInputElement | null>(null);
  const inputId = useId();
  const listId = useId();
  const hits = search.state.kind === "results" ? search.state.hits : [];
  const optionId = (index: number): string => `${listId}-hit-${index}`;

  useEffect(() => {
    if (props.focusRequest > 0) {
      input.current?.focus();
      input.current?.select();
    }
  }, [props.focusRequest]);

  function change(next: string): void {
    setText(next);
    setActive(0);
    search.update(next);
  }

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>): void {
    const hit = hits[active];

    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();

      const step = event.key === "ArrowDown" ? 1 : -1;

      setActive(Math.min(Math.max(active + step, 0), Math.max(hits.length - 1, 0)));
      return;
    }

    if (event.key === "Enter" && hit) {
      event.preventDefault();
      props.onOpenHit(hit);
      return;
    }

    if (event.key === "Escape" && text !== "") {
      event.stopPropagation();
      change("");
    }
  }

  return (
    <>
      <div className="sidebar-search" role="search">
        <label htmlFor={inputId} className="visually-hidden">
          Search conversations
        </label>
        <input
          ref={input}
          id={inputId}
          type="search"
          role="combobox"
          className="search-input"
          placeholder="Search"
          autoComplete="off"
          spellCheck={false}
          aria-expanded={hits.length > 0}
          aria-controls={listId}
          aria-autocomplete="list"
          aria-activedescendant={hits.length > 0 ? optionId(active) : undefined}
          aria-keyshortcuts="Meta+K Control+K"
          value={text}
          onChange={(event) => change(event.target.value)}
          onKeyDown={onKeyDown}
        />
        {text === "" && (
          <kbd className="search-shortcut" aria-hidden="true">
            {IS_MAC ? "⌘K" : "Ctrl K"}
          </kbd>
        )}
      </div>
      {search.state.kind === "idle" ? (
        props.children
      ) : (
        <Suspense fallback={<p className="sidebar-note">Searching…</p>}>
          <SearchResults
            state={search.state}
            listId={listId}
            active={active}
            optionId={optionId}
            onOpen={props.onOpenHit}
            onActive={setActive}
            onRetry={search.retry}
          />
        </Suspense>
      )}
    </>
  );
}
