import { useState, type ReactElement } from "react";
import { createPortal } from "react-dom";

import type { Block } from "../contract/run/block-contract.ts";
import { useFlash } from "../markdown/blocks/use-flash.ts";
import { useActiveRunId } from "../transcript/view/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import type { MenuItem } from "../ui/menu.tsx";
import { CANNOT_FORK, CANNOT_REWIND } from "./gate/fork-gate.ts";
import { canForkFrom, canRewindTo } from "./rewind-choices.ts";
import { LazyRewindDialog } from "./rewind-dialog-lazy.tsx";
import { useChatGate } from "./use-chat-gate.ts";
import { useAgentCanFork } from "./gate/use-agent-fork.ts";
import { useContinueChat } from "./handoff/continue-chat-context.ts";
import { handoffTextUpTo } from "./handoff/handoff-store-text.ts";
import { useForkChat } from "./use-fork-chat.ts";

type UserBlock = Extract<Block, { kind: "user_text" }>;

type RewindFork = {
  items: MenuItem[];
  /* dialog and failure text render beside the row */
  extra: ReactElement;
};

/* a gated row says why when picked */
export function useRewindFork(store: TranscriptStore, block: UserBlock): RewindFork {
  const [open, setOpen] = useState(false);
  const [note, say] = useFlash<string>();
  const activeRun = useActiveRunId(store) !== null;
  const gate = useChatGate(store, activeRun);
  const fork = useForkChat(store.conversationId, block.block_id);
  const agentForks = useAgentCanFork(store.conversationId);
  const continueChat = useContinueChat();
  const rewindBlocked = agentForks ? gate : CANNOT_REWIND;
  const forkBlocked =
    (agentForks ? null : CANNOT_FORK) ??
    gate ??
    (canForkFrom(block) ? null : "Resolve this turn's unknown outcome before forking");
  const items: MenuItem[] = [];

  if (canRewindTo(block)) {
    items.push(
      {
        id: "rewind",
        label: "Rewind to here",
        run: () => (rewindBlocked === null ? setOpen(true) : say(rewindBlocked)),
      },
      continueChat && !agentForks
        ? {
            id: "continue",
            label: "Continue in a new chat",
            run: () => continueChat(handoffTextUpTo(store, block.block_id)),
          }
        : {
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
