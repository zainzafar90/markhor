import { useRef, useState } from "react";

import { failureMessage } from "../api/markhor-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { Block } from "../contract/block-contract.ts";
import type { RewindReply } from "../contract/rewind-reply-contract.ts";
import type { PreparedRewind } from "../rewind/rewind-preview.ts";
import { clearEditDraft, editDraftKey } from "../transcript/message-edit-drafts.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { planFailedRetry, type FailedRetryPlan } from "./resend-failed-plan.ts";
import { finishResend, type ResendOutcome } from "./resend-finish.ts";
import { resumeAfterRetry } from "./resend-resume.ts";
import { resendRewind, type ResendRewind } from "./resend-rewind.ts";
import { resendSendDeps } from "./resend-send.ts";
import { startResend } from "./resend-run.ts";
import { resendUnsent } from "./resend-unsent.ts";

export type ResendState =
  | { kind: "idle" }
  | { kind: "checking" }
  | { kind: "confirm"; prepared: PreparedRewind; text: string | null }
  | { kind: "failed"; message: string };

export type Resend = {
  state: ResendState;
  start(text: string | null): void;
  close(): void;
  afterRewind(text: string | null): (reply: RewindReply) => void;
  /* the dialog's own rewind, stored before it is sent */
  rewind: ResendRewind;
};

export function useResend(
  store: TranscriptStore,
  block: Extract<Block, { kind: "user_text" }>,
): Resend {
  const blockId = block.block_id;
  const session = useAppSession();
  const [state, setState] = useState<ResendState>({ kind: "idle" });
  const chat = store.conversationId;

  const rewound = useRef<string | null>(null);
  const retryId = useRef<string | undefined>(undefined);
  const attempt = useRef(0);
  const keeping = resendRewind({ api: session.api, unsent: resendUnsent }, chat);

  function finish(text: string, id: string): ResendOutcome {
    const outcome = finishResend(resendSendDeps(session, store), chat, id, text);

    if (outcome.kind === "sent" && retryId.current !== undefined) {
      void resumeAfterRetry(session.api, chat, session.reportUnauthorized).then((message) => {
        if (message !== null) {
          setState({ kind: "failed", message });
        }
      });
    }

    return outcome;
  }

  async function start(text: string | null): Promise<void> {
    attempt.current += 1;

    const mine = attempt.current;

    setState({ kind: "checking" });

    const plan: FailedRetryPlan =
      text === null
        ? planFailedRetry(block, (id) => store.blocks.get(id) !== undefined)
        : { kind: "plain" };

    if (attempt.current !== mine) {
      return;
    }

    if (plan.kind === "refused") {
      setState({ kind: "failed", message: plan.message });

      return;
    }

    if (plan.kind === "server") {
      const sent = await session.api.sendAgain(plan.original);

      if (attempt.current === mine) {
        setState(
          sent.kind === "ok"
            ? { kind: "idle" }
            : { kind: "failed", message: failureMessage(sent, session.reportUnauthorized) },
        );
      }

      return;
    }

    retryId.current = plan.kind === "rewind" ? plan.sendId : undefined;

    const started = await startResend(
      {
        api: session.api,
        rewind: (request, own) => keeping(request, own, retryId.current),
        chat,
        newestUserOrdinal: store.blocks.newestUserOrdinal,
        onUnauthorized: session.reportUnauthorized,
        cancelled: () => attempt.current !== mine,
        finish,
      },
      blockId,
      text,
    );

    if (started.kind === "cancelled" || attempt.current !== mine) {
      return;
    }

    if (started.kind === "confirm") {
      setState({ kind: "confirm", prepared: started.prepared, text });
    } else if (started.kind === "failed") {
      setState({ kind: "failed", message: started.message });
    } else {
      clearEditDraft(editDraftKey(chat, blockId));
      setState({ kind: "idle" });
    }
  }

  return {
    state,
    start: (text) => {
      if (state.kind !== "checking") {
        void start(text);
      }
    },
    close: () => {
      attempt.current += 1;
      setState({ kind: "idle" });
    },
    afterRewind: (text) => (reply) => {
      if (rewound.current !== null) {
        clearEditDraft(editDraftKey(chat, blockId));
        finish(text ?? reply.text, rewound.current);
      }
    },
    rewind: (request, text) => {
      rewound.current = request.command_id;

      return keeping(request, text, text === null ? retryId.current : undefined);
    },
  };
}
