import { memo, useEffect, useRef, type KeyboardEvent, type ReactElement } from "react";

import type { FindStore } from "./find-types.ts";

export const FIND_INPUT_ID = "chat-find-input";

const IME_KEY_CODE = 229;

export function focusComposer(): void {
  document.querySelector<HTMLTextAreaElement>(".composer-input")?.focus();
}

/* re-renders on typing only, not on every step */
export const FindInput = memo(function FindInput(props: {
  find: FindStore;
  query: string;
}): ReactElement {
  const { find } = props;
  const input = useRef<HTMLInputElement>(null);

  useEffect(() => {
    input.current?.focus();
  }, []);

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>): void {
    /* Safari ends IME composition with keyCode 229 */
    if (event.nativeEvent.isComposing || event.nativeEvent.keyCode === IME_KEY_CODE) {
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
    <input
      ref={input}
      id={FIND_INPUT_ID}
      className="find-input"
      type="search"
      aria-label="Find in chat"
      placeholder="Find in chat"
      autoComplete="off"
      spellCheck={false}
      value={props.query}
      onChange={(event) => find.setQuery(event.target.value)}
      onKeyDown={onKeyDown}
    />
  );
});
