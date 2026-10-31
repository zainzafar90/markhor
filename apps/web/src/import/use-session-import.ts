import { useQueryClient } from "@tanstack/react-query";
import { useRef, useState } from "react";

import { describeFailure } from "../api/markhor-api.ts";
import { uuidV7 } from "../api/uuid-v7.ts";
import type { AppSession } from "../app/app-session.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import { conversationsKey, envRootKey } from "../environments/env-query-keys.ts";

export type ImportState =
  | { kind: "idle" }
  | { kind: "importing" }
  | { kind: "failed"; message: string };

/* one request key per session, so a retry is the same import */
export function useSessionImport(
  session: AppSession | null,
  projectId: string,
  onImported: (conversationId: string) => void,
): [ImportState, (harness: Harness, nativeSessionId: string) => void] {
  const queryClient = useQueryClient();
  const keys = useRef(new Map<string, string>());
  const [state, setState] = useState<ImportState>({ kind: "idle" });

  function start(harness: Harness, nativeSessionId: string): void {
    if (session === null) {
      setState({ kind: "failed", message: "That server is no longer paired." });
      return;
    }

    const keyFor = `${harness}:${nativeSessionId}`;
    const conversationId = keys.current.get(keyFor) ?? uuidV7();
    const envKey = session.environment.key;

    keys.current.set(keyFor, conversationId);
    setState({ kind: "importing" });
    void session.api
      .importSession(projectId, {
        conversation_id: conversationId,
        harness,
        native_session_id: nativeSessionId,
      })
      .then((result) => {
        if (result.kind !== "ok") {
          setState({ kind: "failed", message: describeFailure(result) });
          return;
        }

        void queryClient.invalidateQueries({ queryKey: conversationsKey(envKey) });
        void queryClient.invalidateQueries({ queryKey: [...envRootKey(envKey), "sessions"] });
        setState({ kind: "idle" });
        onImported(result.value.conversation_id);
      });
  }

  return [state, start];
}
