import { useRef, type ReactElement, type RefObject } from "react";

import { CloseIcon } from "../../art/icon.tsx";
import type { StashSummary } from "../../contract/conversation/draft-stash-contract.ts";
import { useShortcutHint } from "../../shortcuts/use-shortcut-hint.ts";
import { Menu, type MenuItem } from "../../ui/menu.tsx";
import { oldestIfFull, savedAgo, shortPreview } from "./stash-rules.ts";
import type { DraftStash } from "./use-draft-stash.ts";
import { deletesStash } from "./stash-delete-key.ts";

function note(id: string, label: string): MenuItem {
  return { id, label, run: () => {}, disabled: true };
}

function stateRows(stash: DraftStash, keys: string): MenuItem[] {
  if (stash.problem !== null) {
    return [
      note("problem", `Couldn't load the stash: ${stash.problem}`),
      { id: "retry", label: "Retry", run: stash.refresh },
    ];
  }

  if (stash.list === undefined) {
    return [note("loading", "Loading stashed drafts…")];
  }

  return stash.list.entries.length === 0 && stash.pendingRestores.length === 0
    ? [
        note(
          "empty",
          keys === ""
            ? "No stashed drafts."
            : `No stashed drafts. ${keys} stashes the one you are typing.`,
        ),
      ]
    : [];
}

function entryRow(
  stash: DraftStash,
  entry: StashSummary,
  onRestore: (e: StashSummary) => void,
  pending = false,
): MenuItem {
  return {
    id: entry.stash_id,
    label: shortPreview(entry.preview),
    hint: savedAgo(entry.saved_at, Date.now()),
    run: () => onRestore(entry),
    toggle: pending
      ? undefined
      : {
          label: "Delete this stashed draft",
          pressed: false,
          glyph: <CloseIcon size={12} />,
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
  /* desktop: opens under this trigger, no button of its own */
  anchor?: RefObject<HTMLElement | null>;
}): ReactElement {
  const { stash } = props;
  const keys = useShortcutHint("composer.stash")?.cap ?? "";
  const own = useRef<HTMLButtonElement>(null);
  const anchor = props.anchor ?? own;
  const dropping = oldestIfFull(stash.list);
  const count = stash.list?.entries.length;
  const save: MenuItem = {
    id: "save",
    label: dropping
      ? `Stash, dropping "${shortPreview(dropping.preview, 24)}"`
      : "Stash this draft",
    hint: keys,
    disabled:
      props.draft.trim() === "" ||
      stash.saving ||
      stash.list === undefined ||
      stash.problem !== null,
    run: props.onSave,
  };
  const items = [
    save,
    ...stateRows(stash, keys),
    ...(stash.list?.entries ?? [])
      .filter(
        (entry) => !stash.pendingRestores.some((pending) => pending.stash_id === entry.stash_id),
      )
      .map((entry) => entryRow(stash, entry, props.onRestore)),
    ...stash.pendingRestores.map((entry) => entryRow(stash, entry, props.onRestore, true)),
  ];

  return (
    <>
      {props.anchor === undefined && (
        <button
          ref={own}
          type="button"
          className="control-trigger composer-stash"
          aria-haspopup="menu"
          aria-expanded={props.open}
          title={keys === "" ? "Stashed drafts" : `Stashed drafts (${keys} stashes this one)`}
          onClick={() => {
            stash.refresh();
            props.onOpen(!props.open);
          }}
        >
          Stash
          {count !== undefined && count > 0 && (
            <span className="composer-stash-count">{count}</span>
          )}
        </button>
      )}
      {props.open && (
        <div
          onKeyDownCapture={(event) => {
            if (!deletesStash(event.nativeEvent) || !(event.target instanceof Element)) {
              return;
            }

            const remove = event.target
              .closest(".menu-row")
              ?.querySelector<HTMLButtonElement>('[aria-label="Delete this stashed draft"]');

            if (remove) {
              event.preventDefault();
              event.stopPropagation();
              remove.click();
            }
          }}
        >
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
        </div>
      )}
    </>
  );
}
