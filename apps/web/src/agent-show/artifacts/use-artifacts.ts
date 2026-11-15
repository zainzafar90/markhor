import { useQuery } from "@tanstack/react-query";
import { useMemo, useSyncExternalStore } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import { diffQuery } from "../../git/use-diff.ts";
import type { TranscriptStore } from "../../transcript/store/transcript-store.ts";
import { createArtifactBlocksSnapshot } from "./artifacts-blocks.ts";
import {
  artifactListOf,
  changeOf,
  type ArtifactList,
  type Change,
} from "./artifacts-changed-list.ts";

const NO_CHANGES: readonly Change[] = [];

/* shares the chip row's diff read */
export function useArtifacts(
  store: TranscriptStore,
  chat: { conversationId: string; projectId: string | null },
): ArtifactList {
  const session = useAppSession();
  const snapshot = useMemo(() => createArtifactBlocksSnapshot(store.blocks), [store]);
  const blocks = useSyncExternalStore(store.blocks.subscribeAny, snapshot);
  const diff = useQuery({
    ...diffQuery(session, chat.conversationId),
    enabled: chat.projectId !== null,
  });
  const files = diff.data?.kind === "ok" ? diff.data.diff.files : null;
  const changes = useMemo(() => (files === null ? NO_CHANGES : files.map(changeOf)), [files]);

  return useMemo(() => artifactListOf(blocks, changes), [blocks, changes]);
}
