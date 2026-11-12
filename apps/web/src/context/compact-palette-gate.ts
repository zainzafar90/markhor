import { useSyncExternalStore } from "react";

import type { AppSession } from "../app/app-session.ts";
import { compactChat } from "./compact-chat.ts";
import { sendTarget } from "../send/route/send-route.ts";
import type { TranscriptPhase } from "../transcript/run/transcript-phase.ts";

const NO_PHASE: TranscriptPhase = { kind: "loading" };

function noSubscription(): () => void {
  return () => {};
}

/* null: compact can send now */
export function useCompactRefusal(session: AppSession, selected: string | null): string | null {
  const snapshot = useSyncExternalStore(session.sync.subscribe, session.sync.snapshot);
  const store = selected === null ? undefined : session.sync.peek(selected);

  /* environmentId changes only with the phase */
  useSyncExternalStore(store?.subscribePhase ?? noSubscription, store?.phase ?? (() => NO_PHASE));

  if (selected === null) {
    return null;
  }

  const target = sendTarget(
    snapshot.environment?.environment_id ?? null,
    store?.environmentId() ?? null,
  );

  return target.kind === "refused" ? target.message : null;
}

/* the gate can lag one render */
export function compactFromPalette(session: AppSession, selected: string | null): void {
  if (selected === null) {
    return;
  }

  const result = compactChat(session, session.sync.view(selected));

  if (result.kind === "failed") {
    console.error("markhor: palette compact was refused", result.message);
  }
}
