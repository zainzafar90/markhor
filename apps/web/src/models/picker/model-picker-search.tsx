import type { KeyboardEvent, ReactElement, RefObject } from "react";

import { SearchIcon } from "../../art/icon.tsx";

/* combobox over the listbox: focus stays here */
export function ModelPickerSearchField({
  inputRef,
  listId,
  activeId,
  value,
  onChange,
  onKeyDown,
}: {
  inputRef: RefObject<HTMLInputElement | null>;
  listId: string;
  activeId: string | undefined;
  value: string;
  onChange(value: string): void;
  onKeyDown(event: KeyboardEvent<HTMLInputElement>): void;
}): ReactElement {
  return (
    <div className="model-pop-search">
      <SearchIcon size={14} />
      <input
        ref={inputRef}
        type="text"
        role="combobox"
        className="model-pop-input"
        placeholder="Search models"
        aria-label="Search models"
        aria-expanded="true"
        aria-controls={listId}
        aria-activedescendant={activeId}
        aria-autocomplete="list"
        autoComplete="off"
        autoCorrect="off"
        autoCapitalize="none"
        spellCheck={false}
        enterKeyHint="go"
        maxLength={200}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        onKeyDown={onKeyDown}
      />
    </div>
  );
}
