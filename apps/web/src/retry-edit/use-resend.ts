import { useState } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { sendChatMessage } from "../composer/composer-send.ts";
import type { RewindReply } from "../contract/rewind-reply-contract.ts";
import type { PreparedRewind } from "../rewind/rewind-preview.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { finishResend, type ResendOutcome } from "./resend-finish.ts";
import { startResend } from "./resend-run.ts";
import { resendUnsent } from "./resend-unsent.ts";

export type ResendState =
  | { kind: "idle" }
  | { kind: "checking" }
  | { kind: "confirm"; prepared: PreparedRewind; text: string | null }
  | { kind: "failed"; message: string };

export type Resend = {
  state: ResendState;
  /* the turn's own text, or an edit of it */
  start(text: string | null): void;
  close(): void;
  /* what the confirm dialog calls once the server rewound */
  afterRewind(text: string | null): (reply: RewindReply) => void;
};

/* the rewind is one path: this adds only the preview, the send and the unsent text */
export function useResend(store: TranscriptStore, blockId: string): Resend {
  const session = useAppSession();
  const [state, setState] = useState<ResendState>({ kind: "idle" });
  const chat = store.conversationId;

  function finish(text: string): ResendOutcome {
    return finishResend(
      { unsent: resendUnsent, send: (body) => sendChatMessage(session, store, body) },
      chat,
      text,
    );
  }

  async function start(text: string | null): Promise<void> {
    setState({ kind: "checking" });

    const started = await startResend(
      {
        api: session.api,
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
  };
}
