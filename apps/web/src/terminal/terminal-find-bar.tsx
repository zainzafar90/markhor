import { useEffect, useRef, type KeyboardEvent, type ReactElement } from "react";

import type { TerminalFind } from "./use-terminal-find.ts";

function countLabel(find: TerminalFind): string {
  if (find.query === "") {
    return "";
  }

  if (find.matches.length === 0) {
    return "No matches";
  }

  return `${(find.current ?? 0) + 1} of ${find.matches.length}`;
}

export function TerminalFindBar(props: { find: TerminalFind }): ReactElement {
  const { find } = props;
  const input = useRef<HTMLInputElement>(null);

  useEffect(() => {
    input.current?.focus();
  }, []);

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>): void {
    if (event.key === "Enter") {
      event.preventDefault();
      find.step(event.shiftKey ? -1 : 1);
    } else if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      find.hide();
    }
  }

  return (
    <div className="terminal-find" role="search">
      <input
        ref={input}
        className="terminal-find-input"
        type="search"
        aria-label="Find in terminal output"
        placeholder="Find in output"
        value={find.query}
        onChange={(event) => find.search(event.target.value)}
        onKeyDown={onKeyDown}
      />
      <span className="terminal-find-count" aria-live="polite">
        {countLabel(find)}
      </span>
      <button type="button" className="button small quiet" onClick={() => find.step(-1)}>
        Prev
      </button>
      <button type="button" className="button small quiet" onClick={() => find.step(1)}>
        Next
      </button>
      <button type="button" className="button small quiet" onClick={find.hide}>
        Done
      </button>
    </div>
  );
}
