import type { ReactElement } from "react";

import type { PrWrite } from "../contract/pull-request-write-contract.ts";
import { PrCommentBox } from "./pr-comment-box.tsx";
import { usePrCompose } from "./pr-compose-state.ts";

/* mounted only while open; the draft belongs to this thread */
export function PrThreadReply(props: { threadId: string; onClose(): void }): ReactElement {
  const { scope, draft, writer, box } = usePrCompose({ kind: "reply", threadId: props.threadId });

  async function post(): Promise<void> {
    const write: PrWrite = { kind: "reply", thread_id: props.threadId, body: box.text.trim() };
    const mark = draft.mark();
    const posted = await writer.send(write, scope.head, draft.revision());

    if (posted) {
      await draft.afterSent(mark);
      props.onClose();
    }
  }

  function close(): void {
    draft.flush();
    props.onClose();
  }

  return (
    <PrCommentBox
      {...box}
      label="Reply"
      slot={`pr-reply-${props.threadId}`}
      postLabel="Reply"
      focusOnOpen
      onPost={() => void post()}
      onCancel={close}
      onDiscard={() => {
        void draft.discard();
        props.onClose();
      }}
    />
  );
}
