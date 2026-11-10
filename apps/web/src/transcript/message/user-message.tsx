import { lazy, Suspense, useRef, useState, type ReactElement } from "react";

import type { Block } from "../../contract/run/block-contract.ts";
import type { CommandStatus } from "../../contract/run/command-contract.ts";
import { AttachmentPicker } from "../../attachments/attachment-picker.tsx";
import { AttachmentStrip } from "../../attachments/attachment-strip.tsx";
import { MessageAttachments } from "../../attachments/message-attachments.tsx";
import { SentMentionChips } from "../../composer/mention/sent-mention-chips.tsx";
import { QueuedMessage } from "../../queue/queued-message.tsx";
import { ResendButtons } from "../../retry-edit/resend-buttons.tsx";
import { useResend } from "../../retry-edit/use-resend.ts";
import { UserBubbleText } from "../../reply-comments/reply-comment-list.tsx";
import { HeldEditNote } from "../../steer/held-edit-note.tsx";
import { isSteerStatus } from "../../steer/steer-status.ts";
import { AgentOriginTag } from "./agent-origin-tag.tsx";
import { AgentTurnTag } from "../turn-agent/agent-turn-tag.tsx";
import { MessageActionRow } from "./message-action-row.tsx";
import { MessageEditBox } from "./message-edit-box.tsx";
import {
  clearEditDraft,
  editDraftKey,
  readEditDraft,
  writeEditDraft,
} from "./message-edit-drafts.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";
import { UnknownActions } from "../run/unknown-actions.tsx";
import { useIsNewestPrompt } from "./use-newest-prompt.ts";
import { useTapReveal } from "../view/use-tap-reveal.ts";
import "../../styles/steer.css";

const RecoveryNote = lazy(() =>
  import("../run/recovery-note.tsx").then((module) => ({ default: module.RecoveryNote })),
);

type UserBlock = Extract<Block, { kind: "user_text" }>;

export const STATUS_TEXT: Record<CommandStatus, string | null> = {
  queued: "Queued",
  dispatching: "Starting",
  running: null,
  completed: null,
  failed: "Failed",
  interrupted: "Run interrupted",
  dispatch_unknown: "Outcome unknown",
  cancelled: "Cancelled",
  steering: "Sent · waiting for the agent",
  delivered: "Delivered",
};

export function StatusChip(props: { tone: string; label: string }): ReactElement {
  return <span className={`status-chip chip-${props.tone}`}>{props.label}</span>;
}

function SentMessage(props: { store: TranscriptStore; block: UserBlock }): ReactElement {
  const { block, store } = props;
  const label = STATUS_TEXT[block.status];
  const canResolve = block.status === "dispatch_unknown";
  const steer = isSteerStatus(block.status);
  const files = block.attachments ?? [];
  const message = useRef<HTMLElement>(null);
  const reveal = useTapReveal(message);
  const newest = useIsNewestPrompt(store, block.block_id);
  const resend = useResend(store, block);
  const draftKey = editDraftKey(store.conversationId, block.block_id);
  const [editing, setEditing] = useState(() => readEditDraft(draftKey) !== null);

  return (
    <article
      ref={message}
      className={`user-message status-${block.status}`}
      aria-label={steer ? "You, steering the running turn" : "You"}
      data-testid={steer ? "steer-row" : undefined}
      data-status={block.status}
    >
      <AgentOriginTag store={store} blockId={block.block_id} />
      <AgentTurnTag store={store} blockId={block.block_id} />
      {files.length > 0 && (
        <div
          style={{ display: "contents" }}
          onPointerUp={block.text === "" ? reveal.onBubblePointerUp : undefined}
        >
          <MessageAttachments refs={files} />
        </div>
      )}
      {editing && (
        <MessageEditBox
          initial={readEditDraft(draftKey) ?? block.text}
          onChange={(text) => writeEditDraft(draftKey, text)}
          files={{
            above: <AttachmentStrip conversationId={resend.files.key} tiles={resend.files.tiles} />,
            picker: <AttachmentPicker onFiles={resend.files.add} />,
          }}
          label="Edit message"
          sendLabel="Send"
          busy={resend.state.kind === "checking"}
          error={resend.state.kind === "failed" ? resend.state.message : null}
          onSend={resend.start}
          onCancel={() => {
            resend.close();
            clearEditDraft(draftKey);
            setEditing(false);
          }}
        />
      )}
      {!editing && (block.text !== "" || files.length === 0) && (
        <div className="user-bubble" data-find-text="" onPointerUp={reveal.onBubblePointerUp}>
          {block.text ? (
            <UserBubbleText store={store} blockId={block.block_id} text={block.text} />
          ) : (
            <span className="muted">Message text is loading…</span>
          )}
        </div>
      )}
      {!editing && <SentMentionChips text={block.text} />}
      <MessageActionRow
        conversationId={store.conversationId}
        store={store}
        block={block}
        shown={newest || reveal.open}
        revealed={reveal.open}
      >
        <ResendButtons
          store={store}
          block={block}
          resend={resend}
          editing={editing}
          onEdit={() => {
            writeEditDraft(draftKey, readEditDraft(draftKey) ?? block.text);
            setEditing(true);
          }}
        />
      </MessageActionRow>
      {(label || steer) && (
        <div className="message-meta">
          {steer && <span className="steer-marker">Steer</span>}
          {label && <StatusChip tone={block.status} label={label} />}
        </div>
      )}
      {block.recovery && block.command_id && (
        <Suspense fallback={null}>
          <RecoveryNote
            recovery={block.recovery}
            commandId={block.command_id}
            status={block.status}
          />
        </Suspense>
      )}
      {block.command_id && <HeldEditNote commandId={block.command_id} />}
      {canResolve && block.command_id && <UnknownActions block={block} recovery={block.recovery} />}
    </article>
  );
}

export function UserMessage(props: { store: TranscriptStore; block: UserBlock }): ReactElement {
  const { block } = props;

  if (block.status === "queued" && block.command_id) {
    return <QueuedMessage store={props.store} block={block} commandId={block.command_id} />;
  }

  return <SentMessage store={props.store} block={block} />;
}
