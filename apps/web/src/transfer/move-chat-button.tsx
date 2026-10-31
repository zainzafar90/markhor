import { lazy, Suspense, useState, type ReactElement } from "react";

import { MoveIcon } from "../art/icon.tsx";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import { useEnvironments } from "../environments/environments-context.tsx";
import { Tooltip } from "../ui/tooltip.tsx";
import { chatMoveNote } from "./transfer-chat-state.ts";
import { moveChoices } from "./transfer-machines.ts";
import { MOVE_BUTTON_ID } from "./transfer-open.ts";

const TransferSheet = lazy(() =>
  import("./transfer-sheet.tsx").then((module) => ({ default: module.TransferSheet })),
);

const LABEL = "Move to…";

/* the header's move action; without a hub it stays, disabled, and says why */
export function MoveChatButton(props: {
  conversationId: string;
  title: string;
  envKey: string;
  summary: ConversationSummary | null;
  onOpenChat(conversationId: string): void;
}): ReactElement | null {
  const { sessions } = useEnvironments();
  const [open, setOpen] = useState(false);
  const choices = moveChoices(
    sessions.map((session) => session.environment),
    props.envKey,
  );
  const note = chatMoveNote(props.summary?.chat_move);

  if (props.summary === null || note?.kind === "moved-away") {
    return null;
  }

  const reason = choices.kind === "unavailable" ? choices.reason : null;
  const label = reason === null ? LABEL : `${LABEL} ${reason}`;

  return (
    <>
      <Tooltip label={reason ?? LABEL}>
        <button
          id={MOVE_BUTTON_ID}
          type="button"
          className="icon-button"
          aria-label={label}
          aria-haspopup="dialog"
          aria-disabled={reason !== null}
          onClick={() => setOpen(true)}
        >
          <MoveIcon />
        </button>
      </Tooltip>
      {open && (
        <Suspense fallback={null}>
          <TransferSheet
            conversationId={props.conversationId}
            title={props.title}
            sourceEnvKey={props.envKey}
            fixedTargetKey={null}
            resume={note?.kind === "moving" ? note.transferId : null}
            onOpenChat={props.onOpenChat}
            onClose={() => setOpen(false)}
          />
        </Suspense>
      )}
    </>
  );
}
