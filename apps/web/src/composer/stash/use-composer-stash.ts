import { useState } from "react";

import type { StashSummary } from "../../contract/draft-stash-contract.ts";
import type { ComposerText } from "../use-composer-text.ts";
import { oldestIfFull, restoredText } from "./stash-rules.ts";
import { useDraftStash, type DraftStash } from "./use-draft-stash.ts";

export type ComposerStash = {
  stash: DraftStash;
  open: boolean;
  setOpen(open: boolean): void;
  show(): void;
  /* Mod+S: empty or full opens the list */
  stashDraft(): void;
  save(): void;
  restore(entry: StashSummary): void;
};

/* answers arrive later: read() is the draft by then */
export function useComposerStash(draft: ComposerText): ComposerStash {
  const [open, setOpen] = useState(false);
  const stash = useDraftStash(open);

  function show(): void {
    stash.refresh();
    setOpen(true);
  }

  /* newer typing during the save stays */
  function save(): void {
    stash.save(draft.read(), (saved) => {
      if (draft.read() === saved) {
        draft.set("");
      }
    });
  }

  return {
    stash,
    open,
    setOpen,
    show,
    stashDraft() {
      /* nothing to save: show what is saved */
      if (draft.read().trim() === "" || oldestIfFull(stash.list) !== null) {
        show();
        return;
      }

      save();
    },
    save,
    restore(entry) {
      stash.restore(entry, (text) => {
        draft.restoreText(restoredText(draft.read(), text));
        draft.input.current?.focus();
      });
    },
  };
}
