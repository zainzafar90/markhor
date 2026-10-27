import type { ReactElement } from "react";

import { PrCommentBox } from "./pr-comment-box.tsx";
import { usePrCompose } from "./pr-compose-state.ts";

function leaveBox(): void {
  if (document.activeElement instanceof HTMLElement) {
    document.activeElement.blur();
  }
}

/* the draft stays on the server until the comment is posted */
export function PrCommentForm(): ReactElement {
  const { scope, draft, writer, box } = usePrCompose({ kind: "comment", threadId: null });

  async function post(): Promise<void> {
    const mark = draft.mark();
    const posted = await writer.send(
      { kind: "comment", body: box.text.trim() },
      scope.head,
      draft.revision(),
    );

    if (posted) {
      await draft.afterSent(mark);
      writer.reset();
    }
  }

  return (
    <section className="pr-comment-form" aria-label="Add a comment">
      <h3 className="label">Add a comment</h3>
      <PrCommentBox
        {...box}
        label="Comment"
        slot={`pr-compose-${scope.number}`}
        postLabel="Comment"
        onPost={() => void post()}
        onCancel={leaveBox}
        onDiscard={() => void draft.discard()}
      />
    </section>
  );
}
