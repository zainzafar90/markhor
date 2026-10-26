import { useState, type FormEvent, type KeyboardEvent, type ReactElement } from "react";

import { describeFailure, type ApiResult } from "../api/zenro-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import { MessageAttachments } from "../attachments/message-attachments.tsx";
import type { Block } from "../contract/block-contract.ts";
import { useShortcutBindings } from "../shortcuts/use-shortcut-bindings.ts";
import { isSendNowEvent } from "../steer/queued-send-now.ts";
import { SendNowButton } from "../steer/send-now-button.tsx";
import { useQueuedSteer } from "../steer/use-queued-steer.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import "../styles/queued-message.css";
import { moveTarget, useQueueOrder } from "./queue-order.ts";

type UserBlock = Extract<Block, { kind: "user_text" }>;

type Action =
  | { kind: "idle" }
  | { kind: "working" }
  | { kind: "failed"; message: string }
  | { kind: "note"; message: string };

/* a queued message: edit, move or remove it */
export function QueuedMessage(props: {
  store: TranscriptStore;
  block: UserBlock;
  commandId: string;
}): ReactElement {
  const { api } = useAppSession();
  const { bindings } = useShortcutBindings();
  const order = useQueueOrder(props.store.blocks);
  const [draft, setDraft] = useState<string | null>(null);
  const [action, setAction] = useState<Action>({ kind: "idle" });
  const busy = action.kind === "working";
  const up = moveTarget(order, props.commandId, -1);
  const down = moveTarget(order, props.commandId, 1);
  const queuedSteer = useQueuedSteer(props.store, props.block, draft ?? props.block.text);

  async function run(call: () => Promise<ApiResult<unknown>>, onDone?: () => void) {
    setAction({ kind: "working" });

    const result = await call();

    if (result.kind !== "ok") {
      setAction({ kind: "failed", message: describeFailure(result) });
      return;
    }

    setAction({ kind: "idle" });
    onDone?.();
  }

  /* the row leaves only once the steer is stored */
  async function steer(): Promise<void> {
    setAction({ kind: "working" });

    const outcome = await queuedSteer.steer();

    setAction(outcome.ok ? { kind: "idle" } : { kind: "failed", message: outcome.message });
  }

  function save(event?: FormEvent): void {
    event?.preventDefault();

    if (draft === null || draft.trim() === "") {
      return;
    }

    void run(
      () => api.editCommand(props.commandId, { text: draft }),
      () => setDraft(null),
    );
  }

  /* Mod+Enter on the row or its edit box */
  function onRowKeyDown(event: KeyboardEvent<HTMLElement>): void {
    if (!isSendNowEvent(event, bindings)) {
      return;
    }

    event.preventDefault();

    const { state } = queuedSteer;

    if (state.kind === "off") {
      setAction({ kind: "note", message: state.reason });
    } else if (!busy) {
      void steer();
    }
  }

  function onKeyDown(event: KeyboardEvent<HTMLTextAreaElement>): void {
    if (isSendNowEvent(event, bindings)) {
      return;
    }

    if (event.key === "Escape") {
      setDraft(null);
    } else if (event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing) {
      save(event);
    }
  }

  function move(target: { before: string | null } | null): void {
    if (target !== null) {
      void run(() => api.moveCommand(props.commandId, target));
    }
  }

  return (
    <article
      className="user-message status-queued"
      aria-label="You, queued"
      tabIndex={0}
      onKeyDown={onRowKeyDown}
    >
      {props.block.attachments && <MessageAttachments refs={props.block.attachments} />}
      {draft === null ? (
        <div className="user-bubble" data-find-text="">
          {props.block.text}
        </div>
      ) : (
        <form className="queued-edit" onSubmit={save}>
          <textarea
            className="queued-edit-input"
            aria-label="Edit queued message"
            value={draft}
            autoFocus
            onFocus={(event) => event.currentTarget.select()}
            onChange={(event) => setDraft(event.target.value)}
            onKeyDown={onKeyDown}
          />
          <div className="queued-edit-bar">
            <button type="button" className="button small quiet" onClick={() => setDraft(null)}>
              Cancel
            </button>
            <button type="submit" className="button small primary" disabled={busy}>
              Save
            </button>
          </div>
        </form>
      )}
      <SendNowButton state={queuedSteer.state} busy={busy} onSend={() => void steer()} />
      <div className="message-meta">
        <span className="status-chip chip-queued">Queued</span>
      </div>
      {draft === null && (
        <div className="message-actions">
          <button
            type="button"
            className="button small"
            disabled={busy}
            onClick={() => setDraft(props.block.text)}
          >
            Edit
          </button>
          <button
            type="button"
            className="button small"
            aria-label="Move up"
            disabled={busy || !up}
            onClick={() => move(up)}
          >
            ↑
          </button>
          <button
            type="button"
            className="button small"
            aria-label="Move down"
            disabled={busy || !down}
            onClick={() => move(down)}
          >
            ↓
          </button>
          <button
            type="button"
            className="button small quiet"
            disabled={busy}
            onClick={() =>
              void run(() => api.resolveCommand(props.commandId, { action: "cancel" }))
            }
          >
            Remove
          </button>
        </div>
      )}
      {action.kind === "failed" && (
        <p className="message-error" role="alert">
          {action.message}
        </p>
      )}
      <p className="message-hint" role="status">
        {action.kind === "note" ? action.message : null}
      </p>
    </article>
  );
}
