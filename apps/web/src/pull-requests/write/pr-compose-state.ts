import { usePrDraft, type PrDraftState } from "./pr-draft-state.ts";
import type { PrCommentBoxProps } from "../thread/pr-comment-box.tsx";
import { usePrScope, type PrScope } from "../pane/pr-scope.ts";
import { usePrWriter, type PrWriter } from "./pr-write-state.ts";

export type PrCompose = {
  scope: PrScope;
  draft: PrDraftState;
  writer: PrWriter;
  /* the box props every composer shares */
  box: Pick<
    PrCommentBoxProps,
    "text" | "sending" | "offline" | "failure" | "draftNote" | "draftError" | "onText"
  >;
};

type ComposeKind = { kind: "comment"; threadId: null } | { kind: "reply"; threadId: string };

/* one draft and one writer behind a comment box */
export function usePrCompose(target: ComposeKind): PrCompose {
  const scope = usePrScope();
  const draft = usePrDraft({ projectId: scope.projectId, number: scope.number, ...target });
  const writer = usePrWriter();
  const { text } = draft.draft;

  return {
    scope,
    draft,
    writer,
    box: {
      text,
      sending: draft.posting || writer.state.kind === "sending",
      offline: !scope.online,
      failure: writer.state.kind === "failed" ? writer.state : null,
      draftNote: draft.saved && text !== "" ? "Draft saved" : null,
      draftError: draft.saveError,
      onText: (next) => draft.update({ text: next }),
    },
  };
}
