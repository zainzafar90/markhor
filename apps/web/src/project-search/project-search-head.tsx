import type { KeyboardEvent, ReactElement } from "react";

import { CloseIcon } from "../art/icon.tsx";
import type { SearchInput } from "./project-search-queries.ts";

type ProjectSearchHeadProps = {
  listId: string;
  activeId: string | undefined;
  input: SearchInput;
  /* "markhor on vps": where the search ran */
  where: string;
  onInput(input: SearchInput): void;
  onKeyDown(event: KeyboardEvent<HTMLInputElement>): void;
  onClose(): void;
};

type Toggle = {
  field: "caseSensitive" | "wholeWord" | "regex" | "refs";
  label: string;
  text: string;
};

const TOGGLES: readonly Toggle[] = [
  { field: "caseSensitive", label: "Match case", text: "Aa" },
  { field: "wholeWord", label: "Whole word", text: "ab" },
  { field: "regex", label: "Regular expression", text: ".*" },
  { field: "refs", label: "Search reference folders", text: "Refs" },
];

export function ProjectSearchHead(props: ProjectSearchHeadProps): ReactElement {
  const { input } = props;

  return (
    <>
      <div className="palette-head">
        <input
          className="palette-input"
          type="text"
          role="combobox"
          aria-label="Search the project"
          aria-expanded="true"
          aria-controls={props.listId}
          aria-autocomplete="list"
          aria-activedescendant={props.activeId}
          placeholder="Search text in this folder, or in:src/ui text"
          autoComplete="off"
          autoCapitalize="off"
          spellCheck={false}
          autoFocus
          value={input.raw}
          onChange={(event) => props.onInput({ ...input, raw: event.target.value })}
          onKeyDown={props.onKeyDown}
        />
        <button
          type="button"
          className="icon-button palette-head-button"
          aria-label="Close"
          aria-keyshortcuts="Escape"
          onClick={props.onClose}
        >
          <CloseIcon size={16} />
        </button>
      </div>
      <div className="project-search-options">
        {TOGGLES.map((toggle) => (
          <button
            key={toggle.field}
            type="button"
            className="project-search-toggle"
            aria-pressed={input[toggle.field] === true}
            aria-label={toggle.label}
            title={toggle.label}
            onClick={() =>
              props.onInput({ ...input, [toggle.field]: input[toggle.field] !== true })
            }
          >
            {toggle.text}
          </button>
        ))}
        <span className="project-search-where">{props.where}</span>
      </div>
    </>
  );
}
