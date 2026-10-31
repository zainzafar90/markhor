import { useAppSession } from "../../app/app-context.tsx";
import type { TranscriptRow } from "../../transcript/view/transcript-rows.ts";
import type { TranscriptStore } from "../../transcript/store/transcript-store.ts";
import { awayDividerKey, awayPromptOrdinal } from "./away-divider.ts";
import { useAway } from "./away-store.ts";

export function useAwayDivider(
  store: TranscriptStore,
  rows: readonly TranscriptRow[],
): { key: string; since: number } | null {
  const away = useAway();
  const session = useAppSession();

  if (away.kind === "none") {
    return null;
  }

  const entry = away.entries.find(
    (item) => item.id === store.conversationId && item.envKey === session.environment.key,
  );

  if (entry === undefined) {
    return null;
  }

  const ordinal = entry.fromOrdinal ?? awayPromptOrdinal(store.blocks, away.since, true);

  if (ordinal === null) {
    return null;
  }

  const key = awayDividerKey(rows, store.blocks, ordinal);

  return key === null ? null : { key, since: away.since };
}
