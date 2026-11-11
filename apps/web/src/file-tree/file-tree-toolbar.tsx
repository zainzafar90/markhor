import type { KeyboardEvent, ReactElement } from "react";

import { FolderIcon } from "../art/icon.tsx";
import type { RootId } from "../contract/workspace/folder-files-contract.ts";
import { IconButton } from "../ui/icon-button.tsx";
import { PlusIcon } from "../ui/icons.tsx";
import { SelectField } from "../ui/select-field.tsx";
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
  /* null: a reference folder is read-only */
  newFile: { enabled: boolean; onClick(): void } | null;
}): ReactElement {
  const options = props.roots.map((root) => ({
    value: root.id ?? CHAT_VALUE,
    label: root.readOnly ? `${root.label} (read-only)` : root.label,
    icon: <FolderIcon size={15} />,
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
        <SelectField
          compact
          label="Folder"
          value={props.rootId ?? CHAT_VALUE}
          choices={options}
          onChange={(value) => props.onRoot(value === CHAT_VALUE ? null : value)}
        />
      )}
      <div className="file-tree-filter-row">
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
        {props.newFile && (
          <IconButton
            label={props.newFile.enabled ? "New file" : "New file (file edits are off)"}
            disabled={!props.newFile.enabled}
            onClick={props.newFile.onClick}
          >
            <PlusIcon />
          </IconButton>
        )}
      </div>
      {props.filter && (
        <p className="panel-muted file-tree-note" role="status">
          {matchNote(props.filter)}
        </p>
      )}
    </div>
  );
}
