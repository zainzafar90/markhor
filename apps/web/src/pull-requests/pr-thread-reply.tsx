import type { ReactElement } from "react";

import type { PrWrite } from "../contract/pull-request-write-contract.ts";
import { PrCommentBox } from "./pr-comment-box.tsx";
import { usePrDraft } from "./pr-draft-state.ts";
import { usePrScope } from "./pr-scope.ts";
import { usePrWriter } from "./pr-write-state.ts";

/* mounted only while open; the draft belongs to this thread */
export function PrThreadReply(props: { threadId: string; onClose(): void }): ReactElement {
  const scope = usePrScope();
  const { projectId, number } = scope;
  const draft = usePrDraft({ projectId, number, kind: "reply", threadId: props.threadId });
  const writer = usePrWriter(projectId, number, scope.envLabel);
  const { text } = draft.draft;

  async function post(): Promise<void> {
    const write: PrWrite = { kind: "reply", thread_id: props.threadId, body: text.trim() };
    const posted = await writer.send(write, scope.head);

    if (posted) {
      await draft.discard();
      props.onClose();
    }
  }

  function close(): void {
    draft.flush();
    props.onClose();
  }

  return (
    <PrCommentBox
      label="Reply"
      slot={`pr-reply-${props.threadId}`}
      text={text}
      postLabel="Reply"
      sending={writer.state.kind === "sending"}
      offline={!scope.online}
      failure={writer.state.kind === "failed" ? writer.state : null}
      draftNote={draft.saved && text !== "" ? "Draft saved" : null}
      draftError={draft.saveError}
      focusOnOpen
      onText={(next) => draft.update({ text: next })}
      onPost={() => void post()}
      onCancel={close}
      onDiscard={() => {
        void draft.discard();
        props.onClose();
      }}
    />
  );
}
