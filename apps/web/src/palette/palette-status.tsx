import type { ReactElement } from "react";

import type { SearchState } from "../search/search-client.ts";
import type { PaletteMenu } from "./palette-item.ts";
import { messageQuery } from "./palette-model.ts";

function messageNote(state: SearchState, query: string): string | null {
  if (query === "" || state.kind === "idle") {
    return null;
  }

  switch (state.kind) {
    case "loading": {
      return "Searching messages…";
    }
    case "invalid": {
      return `Can't search messages: ${state.message}`;
    }
    case "failed": {
      return `Message search failed: ${state.message}`;
    }
    case "results": {
      return state.hits.length === 0 ? "No message matches" : null;
    }
  }
}

/* one polite live line, then the key hints */
export function PaletteStatus(props: {
  menu: PaletteMenu;
  query: string;
  empty: boolean;
  messages: SearchState;
  onRetry(): void;
}): ReactElement {
  const note = messageNote(props.messages, messageQuery(props.menu, props.query));
  const nothing = props.empty && props.messages.kind !== "loading";

  return (
    <footer className="palette-foot">
      <p className="palette-note" aria-live="polite">
        {nothing ? "Nothing matches" : note}
        {props.messages.kind === "failed" && (
          <button type="button" className="link-button" onClick={props.onRetry}>
            Try again
          </button>
        )}
      </p>
      <p className="palette-keys" aria-hidden="true">
        <kbd className="kbd">↑↓</kbd> move <kbd className="kbd">↵</kbd> open{" "}
        <kbd className="kbd">esc</kbd> {props.menu === "root" ? "close" : "back"}{" "}
        {props.menu === "root" && (
          <>
            <kbd className="kbd">&gt;</kbd> actions
          </>
        )}
      </p>
    </footer>
  );
}
