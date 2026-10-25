import { useRef, type ReactElement } from "react";

import type { StashSummary } from "../../contract/draft-stash-contract.ts";
import { IS_MAC } from "../../palette/use-palette-hotkey.ts";
import { Menu, type MenuItem } from "../../ui/menu.tsx";
import { oldestIfFull, savedAgo, shortPreview } from "./stash-rules.ts";
import type { DraftStash } from "./use-draft-stash.ts";

export const STASH_KEYS = IS_MAC ? "⌘S" : "Ctrl S";

function note(id: string, label: string): MenuItem {
  return { id, label, run: () => {}, disabled: true };
}

function stateRows(stash: DraftStash): MenuItem[] {
  if (stash.problem !== null) {
    return [
      note("problem", `Couldn't load the stash: ${stash.problem}`),
      { id: "retry", label: "Retry", run: stash.refresh },
    ];
  }

  if (stash.list === undefined) {
    return [note("loading", "Loading stashed drafts…")];
  }

  return stash.list.entries.length === 0
    ? [note("empty", `No stashed drafts. ${STASH_KEYS} stashes the one you are typing.`)]
    : [];
}

function entryRow(
  stash: DraftStash,
  entry: StashSummary,
  onRestore: (e: StashSummary) => void,
): MenuItem {
  return {
    id: entry.stash_id,
    label: shortPreview(entry.preview),
    hint: savedAgo(entry.saved_at, Date.now()),
    run: () => onRestore(entry),
    toggle: {
      label: "Delete this stashed draft",
      pressed: false,
      glyph: "×",
      run: () => stash.remove(entry),
    },
  };
}

/* save first; a full stash names what it drops */
export function StashMenu(props: {
  stash: DraftStash;
  draft: string;
  open: boolean;
  onOpen(open: boolean): void;
  onSave(): void;
  onRestore(entry: StashSummary): void;
}): ReactElement {
  const { stash } = props;
  const anchor = useRef<HTMLButtonElement>(null);
  const dropping = oldestIfFull(stash.list);
  const count = stash.list?.entries.length;
  const save: MenuItem = {
    id: "save",
    label: dropping
      ? `Stash, dropping "${shortPreview(dropping.preview, 24)}"`
      : "Stash this draft",
    hint: STASH_KEYS,
    disabled: props.draft.trim() === "" || stash.saving,
    run: props.onSave,
  };
  const items = [
    save,
    ...stateRows(stash),
    ...(stash.list?.entries ?? []).map((entry) => entryRow(stash, entry, props.onRestore)),
  ];

  return (
    <>
      <button
        ref={anchor}
        type="button"
        className="control-trigger composer-stash"
        aria-haspopup="menu"
        aria-expanded={props.open}
        title={`Stashed drafts (${STASH_KEYS} stashes this one)`}
        onClick={() => {
          stash.refresh();
          props.onOpen(!props.open);
        }}
      >
        Stash
        {count !== undefined && count > 0 && <span className="composer-stash-count">{count}</span>}
      </button>
      {props.open && (
        <Menu
          label="Stashed drafts"
          items={items}
          anchor={anchor}
          align="start"
          onClose={(refocus) => {
            props.onOpen(false);

            if (refocus) {
              anchor.current?.focus();
            }
          }}
        />
      )}
    </>
  );
}
