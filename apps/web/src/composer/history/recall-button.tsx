import type { ReactElement } from "react";

import type { ComposerText } from "../use-composer-text.ts";
import type { PromptHistory } from "./use-prompt-history.ts";

/* phones have no ArrowUp; CSS hides it on fine pointers */
export function RecallButton(props: {
  draft: ComposerText;
  history: PromptHistory;
}): ReactElement | null {
  const { draft, history } = props;

  if (!history.hasPrompts || (draft.text !== "" && !history.recalling)) {
    return null;
  }

  return (
    <button
      type="button"
      className="control-trigger composer-recall"
      aria-label="Recall an earlier message"
      onPointerDown={(event) => event.preventDefault()}
      onClick={() => {
        const next = history.step("back");

        if (next !== null) {
          draft.restoreText(next);
        }
      }}
    >
      Recall
    </button>
  );
}
