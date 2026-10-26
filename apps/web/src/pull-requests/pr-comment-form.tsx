import type { ReactElement } from "react";

import { PrCommentBox } from "./pr-comment-box.tsx";
import { usePrDraft } from "./pr-draft-state.ts";
import { usePrScope } from "./pr-scope.ts";
import { usePrWriter } from "./pr-write-state.ts";

function leaveBox(): void {
  if (document.activeElement instanceof HTMLElement) {
    document.activeElement.blur();
  }
}

/* the draft stays on the server until the comment is posted */
export function PrCommentForm(): ReactElement {
  const scope = usePrScope();
  const { projectId, number } = scope;
  const draft = usePrDraft({ projectId, number, kind: "comment", threadId: null });
  const writer = usePrWriter(projectId, number, scope.envLabel);
  const { text } = draft.draft;

  async function post(): Promise<void> {
    const posted = await writer.send({ kind: "comment", body: text.trim() }, scope.head);

    if (posted) {
      await draft.discard();
      writer.reset();
    }
  }

  return (
    <section className="pr-comment-form" aria-label="Add a comment">
      <h3 className="label">Add a comment</h3>
      <PrCommentBox
        label="Comment"
        slot={`pr-compose-${number}`}
        text={text}
        postLabel="Comment"
        sending={writer.state.kind === "sending"}
        offline={!scope.online}
        failure={writer.state.kind === "failed" ? writer.state : null}
        draftNote={draft.saved && text !== "" ? "Draft saved" : null}
        draftError={draft.saveError}
        onText={(next) => draft.update({ text: next })}
        onPost={() => void post()}
        onCancel={leaveBox}
        onDiscard={() => void draft.discard()}
      />
    </section>
  );
}
