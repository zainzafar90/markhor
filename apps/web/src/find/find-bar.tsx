import { memo, useSyncExternalStore, type ReactElement } from "react";

import { CaretIcon, CloseIcon } from "../art/icon.tsx";
import { FindInput, focusComposer } from "./find-input.tsx";
import { closesFind } from "./find-keys.ts";
import type { FindStatus, FindStore, FindView } from "./find-types.ts";

export const FIND_BUTTON_ID = "chat-find-button";

/* the server's MAX_LISTED_BLOCKS */
const MAX_LISTED_BLOCKS = 50_000;

/* after the palette closes and refocuses */
export function clickFindButton(): void {
  setTimeout(() => document.getElementById(FIND_BUTTON_ID)?.click(), 0);
}

function position(view: FindView): number {
  return view.index === null ? 0 : view.index + 1;
}

function notes(view: FindView): string[] {
  const { status } = view;
  const shown: string[] = [];

  if (view.cut) {
    shown.push("Search is limited to 200 characters and 32 words.");
  }

  if (status.kind === "loaded-only") {
    shown.push(`Searching loaded messages only (${status.message}).`);
  }

  if (status.kind === "rejected") {
    shown.push(`Search failed: ${status.message}`);
  }

  if (view.truncated) {
    const limit = MAX_LISTED_BLOCKS.toLocaleString();

    shown.push(`Only the newest ${limit} matching messages are listed.`);
  }

  return shown;
}

/* "12+": at least this many, the server is still counting */
function searchingText(status: Extract<FindStatus, { kind: "searching" }>): string {
  return status.loaded > 0 ? `${status.loaded}+` : "…";
}

function FindCount(props: { view: FindView }): ReactElement {
  const { view } = props;
  const { status } = view;
  const searching = status.kind === "searching";
  const total = view.list.total;
  const none = !searching && total === 0 && view.status.kind !== "empty";

  return (
    <output className="find-count" aria-live="polite" data-none={none || undefined}>
      <span aria-hidden="true">
        {status.kind === "searching" ? searchingText(status) : `${position(view)}/${total}`}
      </span>
      <span className="visually-hidden">
        {status.kind === "searching"
          ? `Searching, ${status.loaded} found so far`
          : `${position(view)} of ${total}`}
      </span>
    </output>
  );
}

export const FindBar = memo(function FindBar(props: { find: FindStore }): ReactElement | null {
  const { find } = props;
  const view = useSyncExternalStore(find.subscribe, find.view);
  const empty = view.list.total === 0;

  if (!view.open) {
    return null;
  }

  return (
    <div
      className="find-bar"
      role="search"
      aria-label="Find in chat"
      onKeyDown={(event) => {
        if (closesFind(event.nativeEvent)) {
          event.preventDefault();
          find.close();
          focusComposer();
        }
      }}
    >
      <FindInput find={find} query={view.query} />
      <FindCount view={view} />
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
      {view.status.kind === "loaded-only" && (
        <button
          type="button"
          className="link-button find-note"
          onClick={() => find.setQuery(view.query)}
        >
          Search the whole chat again
        </button>
      )}
    </div>
  );
});
