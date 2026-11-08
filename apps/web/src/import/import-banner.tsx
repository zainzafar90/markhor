import { useState, type ReactElement } from "react";

import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { useChatPageSettled } from "../transcript/view/transcript-hooks.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { NOT_BACKFILLED, TERMINAL_WARNING } from "./import-copy.ts";
import { skippedLine } from "./session-row-model.ts";
import { useImportStatus } from "./use-import-status.ts";
import "../styles/import.css";

export function ImportBanner(props: {
  conversationId: string;
  store: TranscriptStore;
}): ReactElement | null {
  const imported = useImportStatus(props.conversationId, useChatPageSettled(props.store));

  if (imported === null) {
    return null;
  }

  return (
    <p className="import-banner" role="note">
      <strong>Imported from {HARNESS_LABEL[imported.harness]}.</strong>{" "}
      {skippedLine(imported.skipped)} {NOT_BACKFILLED}
    </p>
  );
}

/* advice only; never stops the terminal */
export function TerminalWarning(props: {
  conversationId: string;
  store: TranscriptStore;
}): ReactElement | null {
  const imported = useImportStatus(props.conversationId, useChatPageSettled(props.store));
  const [dismissed, setDismissed] = useState(false);

  if (imported === null || !imported.terminal_active || dismissed) {
    return null;
  }

  return (
    <div className="terminal-warning" role="alert">
      <span>{TERMINAL_WARNING}</span>
      <button type="button" className="button small" onClick={() => setDismissed(true)}>
        Continue anyway
      </button>
    </div>
  );
}
