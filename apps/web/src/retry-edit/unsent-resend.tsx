import { useRef, type ReactElement } from "react";

import { describeFailure } from "../api/markhor-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import { saveImagesAsFiles } from "../attachments/images-choice/images-as-files-choice.ts";
import { insertSaved } from "../composer/composer-insert.ts";
import { MessageEditBox } from "../transcript/message/message-edit-box.tsx";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { finishResend } from "./resend-finish.ts";
import { surelyNotDone } from "./resend-rewind.ts";
import { resendSendDeps } from "./resend-send.ts";
import { resendUnsent, useUnsent } from "./resend-unsent.ts";
import { putInComposer, singleFlight } from "./files/resend-unsent-composer.ts";
import { restoreFiles, type Restored } from "./files/resend-unsent-restore.ts";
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
  const restoring = useRef(singleFlight<Restored>());
  const shown = { sendId: unsent.sendId, text: unsent.text };

  function sendAgain(text: string): void {
    finishResend(resendSendDeps(session, store), chat, unsent.id, text, shown);
  }

  /* same request again; server replays if already run */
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

    finishResend(resendSendDeps(session, store), chat, unsent.id, text ?? result.value.text, shown);
  }

  /* never discard: text would be lost */
  async function toComposer(): Promise<void> {
    const restored = await restoring.current(() =>
      putInComposer(
        {
          restoreFiles: (ids) =>
            restoreFiles(session.api, session.staging, chat, ids, session.reportUnauthorized),
          keepChoice: () => saveImagesAsFiles(chat, true),
          insertText: (text) => insertSaved(chat, text),
        },
        unsent,
      ),
    );

    if (restored?.kind === "failed") {
      resendUnsent.fail(chat, unsent.id, restored.message);
    } else if (restored !== null) {
      resendUnsent.remove(chat, unsent.id);
    }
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
          onCancel={() => void toComposer()}
        />
      )}
    </article>
  );
}
