import { Suspense, useState, type ReactElement } from "react";

import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import { MovedAwayActions } from "./moved-away-actions.tsx";
import { chatMoveNote } from "./transfer-chat-state.ts";
import "../styles/transfer.css";
import { lazyPane } from "../ui/lazy-pane.tsx";

const TransferSheet = lazyPane(
  () => import("./transfer-sheet.tsx"),
  (module) => module.TransferSheet,
);

function MovingBanner(props: {
  summary: ConversationSummary;
  envKey: string;
  machine: string;
  transferId: string;
  onOpenChat(conversationId: string): void;
}): ReactElement {
  const [open, setOpen] = useState(false);

  return (
    <div className="transfer-banner" role="status">
      <span className="transfer-banner-text">Moving to {props.machine}…</span>
      <button type="button" className="button small" onClick={() => setOpen(true)}>
        Show progress
      </button>
      {open && (
        <Suspense fallback={null}>
          <TransferSheet
            conversationId={props.summary.conversation_id}
            title={props.summary.title}
            sourceEnvKey={props.envKey}
            fixedTargetKey={null}
            resume={props.transferId}
            onOpenChat={props.onOpenChat}
            onClose={() => setOpen(false)}
          />
        </Suspense>
      )}
    </div>
  );
}

export function TransferChatBanner(props: {
  summary: ConversationSummary;
  envKey: string;
  onOpenChat(conversationId: string): void;
}): ReactElement | null {
  const { summary } = props;
  const note = chatMoveNote(summary.chat_move);

  switch (note?.kind) {
    case "moving": {
      return (
        <MovingBanner
          summary={summary}
          envKey={props.envKey}
          machine={note.machine}
          transferId={note.transferId}
          onOpenChat={props.onOpenChat}
        />
      );
    }
    case "moved-away": {
      return (
        <div className="transfer-banner" role="status">
          <span className="transfer-banner-text">Moved to {note.machine} · read only</span>
          <MovedAwayActions
            title={summary.title}
            envKey={props.envKey}
            otherId={note.otherId}
            onOpenChat={props.onOpenChat}
          />
        </div>
      );
    }
    case "moved-here": {
      return (
        <p className="transfer-note">
          Moved from {note.machine}
          {note.branchNote === null ? "" : `. ${note.branchNote}`}
        </p>
      );
    }
    default: {
      return null;
    }
  }
}
