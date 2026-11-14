import type { ReactElement } from "react";

import { NextStepBox } from "./next-step-box.tsx";
import { useClosingStep } from "./use-closing-step.ts";
import type { TranscriptStore } from "../../transcript/store/transcript-store.ts";
import { ComposerQuick } from "../../composer/composer-quick.tsx";
import type { ComposerText } from "../../composer/use-composer-text.ts";

/* the box, else the chips */
export function ClosingReplies(props: {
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
      {boxShown && (
        <NextStepBox
          store={props.store}
          model={props.model}
          closing={closing}
          blocked={props.blocked}
        />
      )}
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
