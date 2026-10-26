import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useMemo, useRef, useState } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { readKeysFor } from "../files/file-read-keys.ts";
import { turnDiffQuery, turnListQuery } from "../git/use-turn-diffs.ts";
import { dotPaths, lastTurnRun, nextSeen, type SeenFiles } from "./file-tree-changed.ts";

export type ChangedFiles = {
  dots: ReadonlySet<string>;
  /* an opened file loses its dot */
  markSeen(path: string): void;
};

const NO_FILES: readonly string[] = [];

/* the chat folder only: the last turn's files, and a re-read of the open one */
export function useChangedFiles(
  conversationId: string,
  openPath: string | null,
  watching: boolean,
): ChangedFiles {
  const session = useAppSession();
  const client = useQueryClient();
  const [seen, setSeen] = useState<SeenFiles>({ runId: null, paths: new Set() });
  const turns = useQuery({ ...turnListQuery(session, conversationId), enabled: watching });
  const runId = turns.data?.kind === "ok" ? lastTurnRun(turns.data.turns) : null;
  const diff = useQuery({
    ...turnDiffQuery(session, conversationId, runId ?? "", { kind: "end" }),
    enabled: watching && runId !== null,
  });
  const loaded = diff.data?.kind === "ok" ? diff.data.diff : null;
  const changed = useMemo(() => loaded?.files.map((file) => file.path) ?? NO_FILES, [loaded]);
  const dots = useMemo(() => dotPaths(changed, runId, seen), [changed, runId, seen]);
  const envKey = session.environment.key;

  const open = useRef(openPath);

  useEffect(() => {
    open.current = openPath;
  }, [openPath]);

  /* only a new turn's list re-reads the open file */
  useEffect(() => {
    const path = open.current;

    if (path === null || !changed.includes(path)) {
      return;
    }

    for (const queryKey of readKeysFor(envKey, conversationId, path, null)) {
      void client.invalidateQueries({ queryKey });
    }
  }, [changed, client, envKey, conversationId]);

  return {
    dots,
    markSeen: (path) => {
      if (runId !== null) {
        setSeen((held) => nextSeen(held, runId, path));
      }
    },
  };
}
