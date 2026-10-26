import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { insertIntoComposer } from "../composer/composer-insert.ts";
import { sendChatMessage } from "../composer/composer-send.ts";
import { MessageEditBox } from "../transcript/message-edit-box.tsx";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { finishResend } from "./resend-finish.ts";
import { resendUnsent, useUnsent } from "./resend-unsent.ts";

/* the chat went back but the new message did not go; the text waits here */
export function UnsentResend(props: { store: TranscriptStore }): ReactElement | null {
  const { store } = props;
  const session = useAppSession();
  const chat = store.conversationId;
  const unsent = useUnsent(chat);

  if (unsent === null) {
    return null;
  }

  function sendAgain(text: string): void {
    finishResend(
      { unsent: resendUnsent, send: (body) => sendChatMessage(session, store, body) },
      chat,
      text,
    );
  }

  /* moving it keeps the text; discarding would lose it */
  function toComposer(): void {
    insertIntoComposer(chat, unsent?.text ?? "");
    resendUnsent.clear(chat);
  }

  return (
    <article className="user-message unsent-resend" aria-label="Message not sent">
      <p className="message-edit-note" role="status">
        Not sent: send again.{unsent.reason === null ? "" : ` ${unsent.reason}`}
      </p>
      <MessageEditBox
        initial={unsent.text}
        label="Message not sent"
        sendLabel="Send again"
        cancelLabel="Put in composer"
        busy={false}
        error={null}
        onSend={sendAgain}
        onCancel={toComposer}
      />
    </article>
  );
}
