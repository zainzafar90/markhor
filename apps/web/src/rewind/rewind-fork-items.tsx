import { useState, type ReactElement } from "react";
import { createPortal } from "react-dom";

import type { Block } from "../contract/run/block-contract.ts";
import { useFlash } from "../markdown/blocks/use-flash.ts";
import { useActiveRunId } from "../transcript/view/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import type { MenuItem } from "../ui/menu.tsx";
import { canForkFrom, canRewindTo } from "./rewind-choices.ts";
import { LazyRewindDialog } from "./rewind-dialog-lazy.tsx";
import { useChatGate } from "./use-chat-gate.ts";
import { useForkChat } from "./use-fork-chat.ts";

type UserBlock = Extract<Block, { kind: "user_text" }>;

export type RewindFork = {
  items: MenuItem[];
  /* the open dialog and failure text, rendered beside the row */
  extra: ReactElement;
};

/* rewind and fork as menu rows; a gated row says why when picked */
export function useRewindFork(store: TranscriptStore, block: UserBlock): RewindFork {
  const [open, setOpen] = useState(false);
  const [note, say] = useFlash<string>();
  const activeRun = useActiveRunId(store) !== null;
  const gate = useChatGate(store, activeRun);
  const fork = useForkChat(store.conversationId, block.block_id);
  const forkBlocked =
    gate ?? (canForkFrom(block) ? null : "Resolve this turn's unknown outcome before forking");
  const items: MenuItem[] = [];

  if (canRewindTo(block)) {
    items.push(
      {
        id: "rewind",
        label: "Rewind to here",
        run: () => (gate === null ? setOpen(true) : say(gate)),
      },
      {
        id: "fork",
        label: "Fork from here",
        run: () => (forkBlocked === null ? fork.start() : say(forkBlocked)),
      },
    );
  }

  const extra = (
    <>
      {note !== null && <span className="message-row-note">{note}</span>}
      {fork.action.kind === "failed" && (
        <span className="message-error" role="alert">
          {fork.action.message}
        </span>
      )}
      {open &&
        createPortal(
          <LazyRewindDialog
            store={store}
            blockId={block.block_id}
            onClose={() => setOpen(false)}
          />,
          document.body,
        )}
    </>
  );

  return { items, extra };
}
