import { useMemo, type ReactElement, type ReactNode } from "react";

import { LineExtensionContext, type LineExtension } from "../../git/diff-line-extension.ts";
import { PrLineBox } from "../thread/pr-line-box.tsx";
import { holdHandlers } from "../thread/pr-line-press.ts";
import { usePrDraft } from "../write/pr-draft-state.ts";
import { PrReviewContext, type PrReview } from "./pr-review-context.ts";
import { addLineComment, removeLineComment } from "./pr-review-draft.ts";
import { reviewEditBlock, REVIEW_BUSY } from "./pr-review-edit.ts";
import { isMarked } from "./pr-review-mark.ts";
import { usePrScope } from "../pane/pr-scope.ts";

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
    posting: state.posting,
    comments,
    saved: state.saved,
    saveError: state.saveError,
    add(comment) {
      const block = reviewEditBlock(state.ready, state.posting);

      if (block !== null) {
        return { kind: "loading", message: block };
      }

      const out = addLineComment(state.draft, comment, scope.head);

      if (out.kind === "full") {
        return out;
      }

      if (!state.update(out.draft)) {
        return { kind: "loading", message: REVIEW_BUSY };
      }

      return { kind: "added" };
    },
    remove: (index) => state.update(removeLineComment(state.draft, index)),
    setSummary: (text) => state.update({ text }),
    setVerdict: (verdict) => state.update({ verdict }),
    discard: state.discard,
    post: state.post,
  };

  return (
    <PrReviewContext value={review}>
      <LineExtensionContext value={extension}>{props.children}</LineExtensionContext>
    </PrReviewContext>
  );
}
