import { useState, type ReactElement } from "react";

import type { Block } from "../contract/block-contract.ts";
import type { CommandStatus } from "../contract/command-contract.ts";
import type { ResolveAction } from "../contract/reply-contract.ts";
import { describeFailure } from "../api/zenro-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import { RecoveryEvidence, RecoveryNote } from "./recovery-note.tsx";
import { useRecovery } from "./transcript-hooks.ts";
import type { RunRecovery } from "./transcript-recovery.ts";
import type { TranscriptStore } from "./transcript-store.ts";

type UserBlock = Extract<Block, { kind: "user_text" }>;

type ActionState = { kind: "idle" } | { kind: "working" } | { kind: "failed"; message: string };

export const STATUS_TEXT: Record<CommandStatus, string | null> = {
  queued: "Queued",
  dispatching: "Starting",
  running: "Running",
  completed: null,
  failed: "Failed",
  interrupted: "Stopped",
  dispatch_unknown: "Outcome unknown",
  cancelled: "Cancelled",
};

export function StatusChip(props: { tone: string; label: string }): ReactElement {
  return <span className={`status-chip chip-${props.tone}`}>{props.label}</span>;
}

function UnknownActions(props: {
  block: UserBlock;
  store: TranscriptStore;
  recovery: RunRecovery | undefined;
}): ReactElement {
  const { api, outbox, sync } = useAppSession();
  const [action, setAction] = useState<ActionState>({ kind: "idle" });
  const commandId = props.block.command_id ?? "";

  async function resolve(choice: ResolveAction, thenSendAgain: boolean): Promise<void> {
    setAction({ kind: "working" });

    const result = await api.resolveCommand(commandId, { action: choice });

    if (result.kind !== "ok") {
      setAction({ kind: "failed", message: describeFailure(result) });
      return;
    }

    const environment = sync.snapshot().environment;

    if (thenSendAgain && environment) {
      outbox.send(props.store.conversationId, props.block.text, environment.environment_id);
    }

    setAction({ kind: "idle" });
  }

  const busy = action.kind === "working";
  const isUnknown = props.block.status === "dispatch_unknown";

  return (
    <div className="message-actions">
      {isUnknown && (
        <p className="message-hint">
          The agent may or may not have run this. Nothing is re-sent on its own.
        </p>
      )}
      {isUnknown && <RecoveryEvidence recovery={props.recovery} />}
      {isUnknown && (
        <button
          type="button"
          className="button small"
          disabled={busy}
          onClick={() => void resolve("mark_done", false)}
        >
          Mark done
        </button>
      )}
      {isUnknown && (
        <button
          type="button"
          className="button small"
          disabled={busy}
          onClick={() => void resolve("cancel", true)}
        >
          Send again as new message
        </button>
      )}
      <button
        type="button"
        className="button small quiet"
        disabled={busy}
        onClick={() => void resolve("cancel", false)}
      >
        Cancel
      </button>
      {action.kind === "failed" && (
        <span className="message-error" role="alert">
          {action.message}
        </span>
      )}
    </div>
  );
}

export function UserMessage(props: { store: TranscriptStore; block: UserBlock }): ReactElement {
  const { block } = props;
  const label = STATUS_TEXT[block.status];
  const canResolve = block.status === "dispatch_unknown" || block.status === "queued";
  const recovery = useRecovery(props.store, block.command_id ?? "");

  return (
    <article className={`user-message status-${block.status}`} aria-label="You">
      <div className="user-bubble">
        {block.text || <span className="muted">Message text is loading…</span>}
      </div>
      {label && (
        <div className="message-meta">
          <StatusChip tone={block.status} label={label} />
        </div>
      )}
      {recovery && (
        <RecoveryNote
          recovery={recovery}
          conversationId={props.store.conversationId}
          text={block.text}
        />
      )}
      {canResolve && block.command_id && (
        <UnknownActions block={block} store={props.store} recovery={recovery} />
      )}
    </article>
  );
}
