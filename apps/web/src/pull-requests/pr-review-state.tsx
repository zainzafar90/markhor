import { useMemo, type ReactElement, type ReactNode } from "react";

import { LineExtensionContext, type LineExtension } from "../git/diff-line-extension.ts";
import { PrLineBox } from "./pr-line-box.tsx";
import { holdHandlers } from "./pr-line-press.ts";
import { usePrDraft } from "./pr-draft-state.ts";
import { PrReviewContext, type PrReview } from "./pr-review-context.ts";
import { addLineComment, removeLineComment } from "./pr-review-draft.ts";
import { isMarked } from "./pr-review-mark.ts";
import { usePrScope } from "./pr-scope.ts";

const LOADING = "Reading your saved review. Try again in a moment.";

/* one review draft per pull request, shared by the Files tab and the tray */
export function PrReviewProvider(props: { children: ReactNode }): ReactElement {
  const scope = usePrScope();
  const state = usePrDraft({
    projectId: scope.projectId,
    number: scope.number,
    kind: "review",
    threadId: null,
  });
  const comments = state.draft.line_comments;
  const extension = useMemo<LineExtension>(
    () => ({
      marked: (path, line) => isMarked(comments, path, line),
      hold: holdHandlers,
      renderBox: (input) => <PrLineBox {...input} />,
    }),
    [comments],
  );
  const review: PrReview = {
    draft: state.draft,
    comments,
    saved: state.saved,
    saveError: state.saveError,
    add(comment) {
      if (!state.ready) {
        return { kind: "loading", message: LOADING };
      }

      const out = addLineComment(state.draft, comment, scope.head);

      if (out.kind === "full") {
        return out;
      }

      state.update(out.draft);

      return { kind: "added" };
    },
    remove: (index) => state.update(removeLineComment(state.draft, index)),
    setSummary: (text) => state.update({ text }),
    setVerdict: (verdict) => state.update({ verdict }),
    discard: state.discard,
    revision: state.revision,
    mark: state.mark,
    afterSent: state.afterSent,
  };

  return (
    <PrReviewContext value={review}>
      <LineExtensionContext value={extension}>{props.children}</LineExtensionContext>
    </PrReviewContext>
  );
}
