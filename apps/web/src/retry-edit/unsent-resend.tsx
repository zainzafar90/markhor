import type { ReactElement } from "react";

import { describeFailure } from "../api/markhor-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import { insertIntoComposer } from "../composer/composer-insert.ts";
import { MessageEditBox } from "../transcript/message-edit-box.tsx";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { finishResend } from "./resend-finish.ts";
import { surelyNotDone } from "./resend-rewind.ts";
import { resendSendDeps } from "./resend-send.ts";
import { resendUnsent, useUnsent } from "./resend-unsent.ts";
import type { Unsent } from "./resend-unsent-store.ts";

/* one article per operation that did not finish */
export function UnsentResend(props: { store: TranscriptStore }): ReactElement | null {
  const unsent = useUnsent(props.store.conversationId);

  if (unsent.length === 0) {
    return null;
  }

  return (
    <>
      {unsent.map((each) => (
        <UnsentOne key={each.id} store={props.store} unsent={each} />
      ))}
    </>
  );
}

function UnsentOne(props: { store: TranscriptStore; unsent: Unsent }): ReactElement {
  const { store, unsent } = props;
  const session = useAppSession();
  const chat = store.conversationId;
  const { rewind } = unsent;
  const shown = { sendId: unsent.sendId, text: unsent.text };
  const retryOf = unsent.retryOf ?? undefined;

  function sendAgain(text: string): void {
    finishResend(resendSendDeps(session, store, retryOf), chat, unsent.id, text, shown);
  }

  /* the same request again: the server replays it if it already ran */
  async function finishRewind(text: string | null): Promise<void> {
    if (rewind === null) {
      return;
    }

    const result = await session.api.rewind(chat, rewind);

    if (result.kind !== "ok") {
      resendUnsent.fail(chat, unsent.id, describeFailure(result));

      if (surelyNotDone(result) && text === null) {
        resendUnsent.fail(
          chat,
          unsent.id,
          `${describeFailure(result)} Discard this and try again.`,
        );
      }

      return;
    }

    finishResend(resendSendDeps(session, store, retryOf), chat, unsent.id, text ?? result.value.text, shown);
  }

  /* never discard: text would be lost */
  function toComposer(): void {
    insertIntoComposer(chat, unsent.text ?? "");
    resendUnsent.remove(chat, unsent.id);
  }

  return (
    <article className="user-message unsent-resend" aria-label="Message not sent">
      <p className="message-edit-note" role="status">
        {rewind === null ? "Not sent: send again." : "Not sent: the rewind may not have finished."}
        {unsent.reason === null ? "" : ` ${unsent.reason}`}
      </p>
      {unsent.text === null ? (
        <p>
          <button
            type="button"
            className="button small primary"
            onClick={() => void finishRewind(null)}
          >
            Finish
          </button>
          <button
            type="button"
            className="button small quiet"
            onClick={() => resendUnsent.remove(chat, unsent.id)}
          >
            Discard
          </button>
        </p>
      ) : (
        <MessageEditBox
          initial={unsent.text}
          label="Message not sent"
          sendLabel="Send again"
          cancelLabel="Put in composer"
          busy={false}
          error={null}
          onSend={rewind === null ? sendAgain : (text) => void finishRewind(text)}
          onCancel={toComposer}
        />
      )}
    </article>
  );
}
