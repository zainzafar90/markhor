import { useRef, useState } from "react";

import { failureMessage } from "../api/markhor-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { Block } from "../contract/run/block-contract.ts";
import type { RewindReply } from "../contract/transfer/rewind-reply-contract.ts";
import type { PreparedRewind } from "../rewind/rewind-preview.ts";
import { clearEditDraft, editDraftKey } from "../transcript/message/message-edit-drafts.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { planFailedRetry, type FailedRetryPlan } from "./resend-failed-plan.ts";
import { useEditFiles } from "./files/use-edit-files.ts";
import { useResendCopies } from "./files/use-resend-copies.ts";
import { finishResend, type ResendOutcome } from "./resend-finish.ts";
import type { ResendRewind } from "./resend-rewind.ts";
import { resendSendDeps } from "./resend-send.ts";
import { startResend } from "./resend-run.ts";

type ResendState =
  | { kind: "idle" }
  | { kind: "checking" }
  | { kind: "confirm"; prepared: PreparedRewind; text: string | null }
  | { kind: "failed"; message: string };

export type Resend = {
  state: ResendState;
  start(text: string | null): void;
  close(): void;
  afterRewind(text: string | null): (reply: RewindReply) => void;
  /* stored before it is sent */
  rewind: ResendRewind;
  /* new files added while editing */
  files: ReturnType<typeof useEditFiles>;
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
  const retryOf = useRef<string | undefined>(undefined);
  const attempt = useRef(0);
  const files = useEditFiles(chat, blockId);
  const { dropCopies, keepingFiles, keepFiles } = useResendCopies(block, chat, attempt, {
    ids: () => {
      const gate = files.gate();

      return gate.kind === "ready" ? gate.ids : [];
    },
    sent: files.taken,
  });

  function finish(text: string, id: string): ResendOutcome {
    return finishResend(resendSendDeps(session, store), chat, id, text);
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

    const newFiles = text === null ? null : files.gate();

    if (newFiles?.kind === "blocked") {
      setState({ kind: "failed", message: newFiles.message });

      return;
    }

    const notKept = await keepFiles(mine);

    if (attempt.current !== mine) {
      return;
    }

    if (notKept !== null) {
      setState({ kind: "failed", message: notKept });

      return;
    }

    retryId.current = plan.kind === "rewind" ? plan.sendId : undefined;
    retryOf.current = plan.kind === "rewind" ? plan.original : undefined;

    const started = await startResend(
      {
        api: session.api,
        rewind: (request, own) => keepingFiles(request, own, retryId.current, retryOf.current),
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
    files,
    start: (text) => {
      if (state.kind !== "checking") {
        void start(text);
      }
    },
    close: () => {
      attempt.current += 1;
      dropCopies();
      files.discard();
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

      const retrying = text === null;

      return keepingFiles(
        request,
        text,
        retrying ? retryId.current : undefined,
        retrying ? retryOf.current : undefined,
      );
    },
  };
}
