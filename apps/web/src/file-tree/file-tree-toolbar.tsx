import type { KeyboardEvent, ReactElement } from "react";

import type { RootId } from "../contract/folder-files-contract.ts";
import { FILTER_LIMIT, MAX_QUERY, type FilterResult } from "./file-tree-filter.ts";
import type { TreeRoot } from "./file-tree-roots.ts";

const CHAT_VALUE = "chat";

function matchNote(filter: FilterResult): string {
  if (filter.paths.length === 0) {
    return "No file matches.";
  }

  return filter.more ? `${FILTER_LIMIT}+ matches` : `${filter.paths.length} matches`;
}

export function FileTreeToolbar(props: {
  roots: readonly TreeRoot[];
  rootId: RootId;
  query: string;
  filter: FilterResult | null;
  onRoot(id: RootId): void;
  onQuery(query: string): void;
  /* Enter opens the best match */
  onEnter(): void;
}): ReactElement {
  const options = props.roots.map((root) => ({
    value: root.id ?? CHAT_VALUE,
    label: root.readOnly ? `${root.label} (read-only)` : root.label,
  }));

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>): void {
    if (event.key === "Enter") {
      event.preventDefault();
      props.onEnter();
    } else if (event.key === "Escape" && props.query !== "") {
      event.preventDefault();
      event.stopPropagation();
      props.onQuery("");
    }
  }

  return (
    <div className="file-tree-toolbar">
      {props.roots.length > 1 && (
        <select
          className="file-tree-root"
          aria-label="Folder"
          value={props.rootId ?? CHAT_VALUE}
          onChange={(event) =>
            props.onRoot(event.target.value === CHAT_VALUE ? null : event.target.value)
          }
        >
          {options.map((option) => (
            <option key={option.value} value={option.value}>
              {option.label}
            </option>
          ))}
        </select>
      )}
      <input
        type="search"
        className="input file-tree-filter"
        aria-label="Filter files"
        placeholder="Filter files"
        autoComplete="off"
        autoCapitalize="off"
        spellCheck={false}
        maxLength={MAX_QUERY}
        value={props.query}
        onChange={(event) => props.onQuery(event.target.value)}
        onKeyDown={onKeyDown}
      />
      {props.filter && (
        <p className="panel-muted file-tree-note" role="status">
          {matchNote(props.filter)}
        </p>
      )}
    </div>
  );
}
