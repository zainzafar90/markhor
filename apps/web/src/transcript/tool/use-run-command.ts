import { useCallback } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import { sendChatMessage } from "../../composer/composer-send.ts";
import { runCommandMessage, type RunCommand } from "../../markdown/code/code-run.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";

/* the agent runs it; nothing runs locally */
export function useRunCommand(store: TranscriptStore): RunCommand {
  const session = useAppSession();

  return useCallback(
    (code: string) => sendChatMessage(session, store, runCommandMessage(code)),
    [session, store],
  );
}
