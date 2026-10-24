import { useSyncExternalStore, type ReactElement } from "react";

import type { Harness } from "../contract/harness-contract.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import "../styles/composer-footer.css";
import type { TranscriptStore } from "../transcript/transcript-store.ts";

/* model shows once a run starts here */
export function ComposerFooter(props: {
  store: TranscriptStore;
  harness: Harness | null;
}): ReactElement | null {
  const { store, harness } = props;
  const model = useSyncExternalStore(store.blocks.subscribeAny, store.runClock.model);

  if (harness === null && model === null) {
    return null;
  }

  return (
    <div className="composer-footer">
      <span className="composer-agent">
        {harness && <span>{HARNESS_LABEL[harness]}</span>}
        {model && <span className="composer-model">{model}</span>}
      </span>
    </div>
  );
}
