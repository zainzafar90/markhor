import { useQuery } from "@tanstack/react-query";
import { useMemo } from "react";

import { failureMessage } from "../api/zenro-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { FolderFiles } from "../contract/folder-files-contract.ts";
import { envRootKey } from "../environments/env-query-keys.ts";
import type { PaletteItem } from "../palette/palette-item.ts";
import { fileItems } from "./file-items.ts";

/* idle: nobody asked for this chat's files */
export type FilesLoad =
  | { kind: "idle" }
  | { kind: "loading" }
  | { kind: "failed"; message: string }
  | { kind: "ready"; truncated: boolean; count: number };

/* root: the chat's absolute folder */
export type FolderListing = {
  files: readonly string[] | null;
  root: string | null;
  load: FilesLoad;
  retry(): void;
};

export type FolderFilesState = { items: readonly PaletteItem[]; load: FilesLoad; retry(): void };

/* the server keeps listings briefly; reopen reuses */
const FRESH_MS = 20_000;

/* one cached listing per chat: palette and @ share it */
export function useFolderListing(conversationId: string | null, wanted: boolean): FolderListing {
  const session = useAppSession();
  const query = useQuery({
    queryKey: [...envRootKey(session.environment.key), "files", conversationId],
    queryFn: async (): Promise<FolderFiles> => {
      const result = await session.api.listFiles(conversationId ?? "");

      if (result.kind !== "ok") {
        throw new Error(failureMessage(result, session.reportUnauthorized));
      }

      return result.value;
    },
    enabled: wanted && conversationId !== null,
    staleTime: FRESH_MS,
    retry: false,
  });
  let load: FilesLoad = { kind: "idle" };

  if (query.error) {
    load = { kind: "failed", message: query.error.message };
  } else if (query.data) {
    load = { kind: "ready", truncated: query.data.truncated, count: query.data.files.length };
  } else if (wanted && conversationId !== null) {
    load = { kind: "loading" };
  }

  return {
    files: query.data?.files ?? null,
    root: query.data?.root ?? null,
    load,
    retry: () => void query.refetch(),
  };
}

export function useFolderFiles(conversationId: string | null, wanted: boolean): FolderFilesState {
  const envKey = useAppSession().environment.key;
  const listing = useFolderListing(conversationId, wanted);
  const { files } = listing;
  const items = useMemo(
    () => (files && conversationId ? fileItems(envKey, conversationId, files) : []),
    [envKey, conversationId, files],
  );

  return { items, load: listing.load, retry: listing.retry };
}
