import { useState } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { RewindReply } from "../contract/rewind-reply-contract.ts";
import type { PreparedRewind } from "../rewind/rewind-preview.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { finishResend, type ResendOutcome } from "./resend-finish.ts";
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

export function useResend(store: TranscriptStore, blockId: string): Resend {
  const session = useAppSession();
  const [state, setState] = useState<ResendState>({ kind: "idle" });
  const chat = store.conversationId;

  function finish(text: string): ResendOutcome {
    return finishResend(resendSendDeps(session, store), chat, text);
  }

  async function start(text: string | null): Promise<void> {
    setState({ kind: "checking" });

    const started = await startResend(
      {
        api: session.api,
        rewind: resendRewind({ api: session.api, unsent: resendUnsent }, chat),
        chat,
        newestUserOrdinal: store.blocks.newestUserOrdinal,
        onUnauthorized: session.reportUnauthorized,
        finish,
      },
      blockId,
      text,
    );

    if (started.kind === "confirm") {
      setState({ kind: "confirm", prepared: started.prepared, text });
    } else if (started.kind === "failed") {
      setState({ kind: "failed", message: started.message });
    } else {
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
    close: () => setState({ kind: "idle" }),
    afterRewind: (text) => (reply) => {
      finish(text ?? reply.text);
    },
    rewind: resendRewind({ api: session.api, unsent: resendUnsent }, chat),
  };
}
