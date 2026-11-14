import type { ReactElement } from "react";

import { NextStepBox } from "../agent-show/next-step/next-step-box.tsx";
import { useClosingStep } from "../agent-show/next-step/use-closing-step.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { ComposerQuick } from "./composer-quick.tsx";
import type { ComposerText } from "./use-composer-text.ts";

/* one row of replies: the box, else the chips */
export function ComposerClosing(props: {
  store: TranscriptStore;
  draft: ComposerText;
  model: string | null;
  offered: boolean;
  blocked: boolean;
}): ReactElement {
  const closing = useClosingStep(props.store);
  const boxShown = props.offered && closing !== null;

  return (
    <>
      {boxShown && <NextStepBox store={props.store} model={props.model} closing={closing} />}
      <ComposerQuick
        store={props.store}
        draft={props.draft}
        model={props.model}
        offered={props.offered && !boxShown}
        blocked={props.blocked}
      />
    </>
  );
}
