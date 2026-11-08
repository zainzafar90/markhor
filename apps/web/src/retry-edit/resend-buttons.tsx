import { useQuery } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";
import { createPortal } from "react-dom";

import { Icon } from "../art/icon.tsx";
import { useAppSession } from "../app/app-context.tsx";
import type { Block } from "../contract/run/block-contract.ts";
import { useFlash } from "../markdown/blocks/use-flash.ts";
import { resumeOfferQuery } from "../schedule/schedule-queries.ts";
import { offerFor, usageLimitNote, usageLimitResetAt } from "../schedule/schedule-resume-model.ts";
import { resendCopy } from "../rewind/rewind-copy.ts";
import { LazyRewindDialog } from "../rewind/rewind-dialog-lazy.tsx";
import { useChatGate } from "../rewind/use-chat-gate.ts";
import { useActiveRunId } from "../transcript/view/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { failedRunOfTurn } from "./limit/resend-usage-limit.ts";
import { resendPreviewQuery } from "./resend-queries.ts";
import { resendGate, type ResendKind } from "./resend-route.ts";
import type { Resend } from "./use-resend.ts";

type UserBlock = Extract<Block, { kind: "user_text" }>;

const LABEL: Record<ResendKind, string> = { retry: "Retry", edit: "Edit" };

function KindIcon(props: { kind: ResendKind }): ReactElement {
  return (
    <Icon size={14}>
      {props.kind === "retry" ? (
        <>
          <path d="M21 12a9 9 0 1 1-3-6.7" />
          <path d="M21 4v5h-5" />
        </>
      ) : (
        <path d="M4 20h4L19 9l-4-4L4 16zM13.5 6.5l4 4" />
      )}
    </Icon>
  );
}

export function ResendButtons(props: {
  store: TranscriptStore;
  block: UserBlock;
  resend: Resend;
  editing: boolean;
  onEdit(): void;
}): ReactElement | null {
  const { store, block, resend } = props;
  const session = useAppSession();
  const preview = useQuery({
    ...resendPreviewQuery(session, store.conversationId, block.block_id),
    enabled: false,
  });
  const [note, say] = useFlash<string>();
  const activeRun = useActiveRunId(store) !== null;
  const chatGate = useChatGate(store, activeRun);
  const [openedAt] = useState(Date.now);
  const offers = useQuery({
    ...resumeOfferQuery(session, store.conversationId),
    enabled: block.status === "failed",
  });
  const failedRun = failedRunOfTurn(block, offers.data?.offer ?? null, store.blocks.get);
  const resetAt = usageLimitResetAt(
    failedRun !== null && offers.data ? offerFor(offers.data, failedRun) : null,
    failedRun,
    openedAt,
  );
  const retry = resendGate(block, "retry", preview.data);
  const edit = resendGate(block, "edit", preview.data);
  const confirming = resend.state.kind === "confirm" ? resend.state : null;

  if (retry.kind === "hidden") {
    return null;
  }

  function reasonFor(kind: ResendKind): string | null {
    const gate = kind === "retry" ? retry : edit;

    if (chatGate !== null) {
      return chatGate;
    }

    return gate.kind === "off" ? gate.reason : null;
  }

  function button(kind: ResendKind, run: () => void): ReactElement {
    const reason = reasonFor(kind);
    const busy = resend.state.kind === "checking";

    return (
      <button
        type="button"
        className="message-row-button"
        aria-label={LABEL[kind]}
        aria-disabled={reason !== null || busy || undefined}
        aria-busy={(kind === "retry" && busy) || undefined}
        title={reason ?? LABEL[kind]}
        onPointerEnter={() => void preview.refetch()}
        onFocus={() => void preview.refetch()}
        onClick={() => {
          if (reason !== null) {
            say(reason);
          } else if (!busy) {
            run();
          }
        }}
      >
        <KindIcon kind={kind} />
        {LABEL[kind]}
      </button>
    );
  }

  return (
    <>
      {button("retry", () => resend.start(null))}
      {button("edit", props.onEdit)}
      {resetAt !== null && <span className="message-row-note">{usageLimitNote(resetAt)}</span>}
      {note !== null && <span className="message-row-note">{note}</span>}
      {resend.state.kind === "failed" && !props.editing && (
        <span className="message-error" role="alert">
          {resend.state.message}
        </span>
      )}
      {confirming !== null &&
        createPortal(
          <LazyRewindDialog
            store={store}
            blockId={block.block_id}
            copy={resendCopy(props.editing ? "Send the edited message" : "Retry this turn")}
            prepared={confirming.prepared}
            onRewound={resend.afterRewind(confirming.text)}
            rewind={(request) => resend.rewind(request, confirming.text)}
            onClose={resend.close}
          />,
          document.body,
        )}
    </>
  );
}
