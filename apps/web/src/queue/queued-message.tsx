import { useState, type FormEvent, type KeyboardEvent, type ReactElement } from "react";

import { describeFailure } from "../api/markhor-api.ts";
import type { ApiResult } from "../api/api-result.ts";
import { useAppSession } from "../app/app-context.tsx";
import { MessageAttachments } from "../attachments/message-attachments.tsx";
import type { Block } from "../contract/run/block-contract.ts";
import { useShortcutBindings } from "../shortcuts/use-shortcut-bindings.ts";
import { isSendNowEvent } from "../steer/queued-send-now.ts";
import { sendNowHold } from "../steer/send-now-hold.ts";
import { useHeldEdit } from "../steer/use-held-edit.ts";
import { SendNowButton } from "../steer/send-now-button.tsx";
import { useQueuedSteer } from "../steer/use-queued-steer.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import "../styles/queued-message.css";
import { useQueueSkip } from "../transcript/view/transcript-hooks.ts";
import { queueSkipText } from "./queue-skip-text.ts";
import { moveTarget, useQueueOrder } from "./queue-order.ts";
import { QueuedActions } from "./queued-actions.tsx";
import { QueuedEditForm } from "./queued-edit-form.tsx";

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
  const skip = useQueueSkip(props.store);
  const hint = action.kind === "note" ? action.message : queueSkipText(skip);
  const mounted = useHeldEdit(props.commandId, draft, props.block.text);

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

  /* row leaves only once the steer is stored */
  async function steer(): Promise<void> {
    const text = draft ?? props.block.text;

    setAction({ kind: "working" });
    sendNowHold.sending(props.commandId, text);

    const outcome = await queuedSteer.steer();

    sendNowHold.settle(props.commandId, text, outcome);

    /* mounted rows show failure; gone ones leave note */
    if (!outcome.ok && mounted.current) {
      sendNowHold.dismiss(props.commandId);
      sendNowHold.track(props.commandId, text === props.block.text ? null : text);
    }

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
        <QueuedEditForm
          draft={draft}
          busy={busy}
          onChange={setDraft}
          onCancel={() => setDraft(null)}
          onSave={save}
          onKeyDown={onKeyDown}
        />
      )}
      <div className="message-row queued-row" data-revealed>
        <span className="status-chip chip-queued">Queued</span>
        <SendNowButton state={queuedSteer.state} busy={busy} onSend={() => void steer()} />
        {draft === null && (
          <QueuedActions
            busy={busy}
            onEdit={() => setDraft(props.block.text)}
            onUp={up ? () => move(up) : null}
            onDown={down ? () => move(down) : null}
            onRemove={() =>
              void run(() => api.resolveCommand(props.commandId, { action: "cancel" }))
            }
          />
        )}
      </div>
      {action.kind === "failed" && (
        <p className="message-error" role="alert">
          {action.message}
        </p>
      )}
      <p className="message-hint" role="status" hidden={hint === null}>
        {hint}
      </p>
    </article>
  );
}
