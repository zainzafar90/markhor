import { useState, type ReactElement } from "react";
import { createPortal } from "react-dom";

import { BranchIcon, Icon } from "../art/icon.tsx";
import type { Block } from "../contract/block-contract.ts";
import { useFlash } from "../markdown/use-flash.ts";
import { useActiveRunId } from "../transcript/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { canForkFrom, canRewindTo } from "./rewind-choices.ts";
import { LazyRewindDialog } from "./rewind-dialog-lazy.tsx";
import { useChatGate } from "./use-chat-gate.ts";
import { useForkChat } from "./use-fork-chat.ts";

type UserBlock = Extract<Block, { kind: "user_text" }>;

function RewindIcon(): ReactElement {
  return (
    <Icon size={14}>
      <path d="M3 7v5h5" />
      <path d="M3.5 12A9 9 0 1 1 6 18.4" />
    </Icon>
  );
}

/* the pair sits under a finished turn's message */
export function RewindForkButtons(props: {
  store: TranscriptStore;
  block: UserBlock;
}): ReactElement | null {
  const { store, block } = props;
  const [open, setOpen] = useState(false);
  const [note, say] = useFlash<string>();
  const activeRun = useActiveRunId(store) !== null;
  const gate = useChatGate(store, activeRun);
  const fork = useForkChat(store.conversationId, block.block_id);

  if (!canRewindTo(block)) {
    return null;
  }

  const blocked = gate;
  const forkBlocked =
    gate ?? (canForkFrom(block) ? null : "Resolve this turn's unknown outcome before forking");

  return (
    <>
      <button
        type="button"
        className="message-row-button"
        aria-label="Rewind to here"
        aria-disabled={blocked !== null || undefined}
        title={blocked ?? "Rewind to here"}
        onClick={() => (blocked === null ? setOpen(true) : say(blocked))}
      >
        <RewindIcon />
      </button>
      <button
        type="button"
        className="message-row-button"
        aria-label="Fork from here"
        aria-disabled={forkBlocked !== null || undefined}
        aria-busy={fork.action.kind === "working" || undefined}
        title={forkBlocked ?? "Fork from here"}
        onClick={() => (forkBlocked === null ? fork.start() : say(forkBlocked))}
      >
        <BranchIcon size={14} />
      </button>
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
}
