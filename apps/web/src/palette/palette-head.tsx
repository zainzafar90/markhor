import { useRef, type KeyboardEvent, type ReactElement } from "react";

import { BackIcon, CloseIcon } from "../art/icon.tsx";

export type PaletteHeadProps = {
  label: string;
  placeholder: string;
  listId: string;
  activeId: string | undefined;
  query: string;
  inSubmenu: boolean;
  onQuery(query: string): void;
  onKeyDown(event: KeyboardEvent<HTMLInputElement>): void;
  onBack(): void;
  onClose(): void;
};

/* touch and screen readers have no Escape key */
export function PaletteHead(props: PaletteHeadProps): ReactElement {
  const input = useRef<HTMLInputElement>(null);

  return (
    <div className="palette-head">
      {props.inSubmenu && (
        <button
          type="button"
          className="icon-button palette-head-button"
          aria-label="Back"
          aria-keyshortcuts="Escape"
          onClick={() => {
            props.onBack();
            input.current?.focus();
          }}
        >
          <BackIcon size={16} />
        </button>
      )}
      <input
        ref={input}
        className="palette-input"
        type="text"
        role="combobox"
        aria-label={props.label}
        aria-expanded="true"
        aria-controls={props.listId}
        aria-autocomplete="list"
        aria-activedescendant={props.activeId}
        placeholder={props.placeholder}
        autoComplete="off"
        spellCheck={false}
        autoFocus
        value={props.query}
        onChange={(event) => props.onQuery(event.target.value)}
        onKeyDown={props.onKeyDown}
      />
      <button
        type="button"
        className="icon-button palette-head-button"
        aria-label="Close"
        aria-keyshortcuts={props.inSubmenu ? undefined : "Escape"}
        onClick={props.onClose}
      >
        <CloseIcon size={16} />
      </button>
    </div>
  );
}
