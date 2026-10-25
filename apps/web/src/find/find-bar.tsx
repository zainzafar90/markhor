import {
  useEffect,
  useRef,
  useSyncExternalStore,
  type KeyboardEvent,
  type ReactElement,
} from "react";

import { CaretIcon, CloseIcon } from "../art/icon.tsx";
import type { FindStore, FindView } from "./find-types.ts";

export const FIND_INPUT_ID = "chat-find-input";

export const FIND_BUTTON_ID = "chat-find-button";

/* after the palette closes and refocuses */
export function clickFindButton(): void {
  setTimeout(() => document.getElementById(FIND_BUTTON_ID)?.click(), 0);
}

/* the server's MAX_LISTED_BLOCKS */
const MAX_LISTED_BLOCKS = 5_000;

function countText(view: FindView): string {
  return `${view.index === null ? 0 : view.index + 1}/${view.list.total}`;
}

function notes(view: FindView): string[] {
  const { status } = view;
  const shown: string[] = [];

  if (view.cut) {
    shown.push("Search is limited to 200 characters.");
  }

  if (status.kind === "loaded-only") {
    shown.push(`Searching loaded messages only (${status.message}).`);
  }

  if (status.kind === "rejected") {
    shown.push(`Search failed: ${status.message}`);
  }

  if (view.truncated) {
    shown.push(
      `Only the newest ${MAX_LISTED_BLOCKS.toLocaleString()} matching messages are listed.`,
    );
  }

  return shown;
}

export function focusComposer(): void {
  document.querySelector<HTMLTextAreaElement>(".composer-input")?.focus();
}

export function FindBar(props: { find: FindStore }): ReactElement | null {
  const { find } = props;
  const view = useSyncExternalStore(find.subscribe, find.view);
  const input = useRef<HTMLInputElement>(null);
  const searching = view.status.kind === "searching";
  const empty = view.list.total === 0;

  useEffect(() => {
    if (view.open) {
      input.current?.focus();
    }
  }, [view.open]);

  if (!view.open) {
    return null;
  }

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>): void {
    if (event.nativeEvent.isComposing) {
      return;
    }

    if (event.key === "Enter") {
      event.preventDefault();
      find.step(event.shiftKey ? -1 : 1);
    }

    if (event.key === "Escape") {
      event.preventDefault();
      find.close();
      focusComposer();
    }
  }

  return (
    <div className="find-bar" role="search" aria-label="Find in chat">
      <input
        ref={input}
        id={FIND_INPUT_ID}
        className="find-input"
        type="search"
        aria-label="Find in chat"
        placeholder="Find in chat"
        autoComplete="off"
        spellCheck={false}
        value={view.query}
        onChange={(event) => find.setQuery(event.target.value)}
        onKeyDown={onKeyDown}
      />
      <output className="find-count" aria-live="polite" data-searching={searching || undefined}>
        <span aria-hidden="true">{searching ? "…" : countText(view)}</span>
        <span className="visually-hidden">
          {searching
            ? "Searching"
            : `${view.index === null ? 0 : view.index + 1} of ${view.list.total}`}
        </span>
      </output>
      <button
        type="button"
        className="icon-button find-step find-prev"
        aria-label="Previous match"
        disabled={empty}
        onClick={() => find.step(-1)}
      >
        <CaretIcon size={14} />
      </button>
      <button
        type="button"
        className="icon-button find-step"
        aria-label="Next match"
        disabled={empty}
        onClick={() => find.step(1)}
      >
        <CaretIcon size={14} />
      </button>
      <button
        type="button"
        className="icon-button"
        aria-label="Close find"
        onClick={() => {
          find.close();
          focusComposer();
        }}
      >
        <CloseIcon size={14} />
      </button>
      {notes(view).map((note) => (
        <p key={note} className="find-note" role="status">
          {note}
        </p>
      ))}
    </div>
  );
}
