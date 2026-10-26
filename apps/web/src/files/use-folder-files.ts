import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useMemo } from "react";

import { failureMessage } from "../api/zenro-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { FileSource, FolderFiles, RootId } from "../contract/folder-files-contract.ts";
import type { PaletteItem } from "../palette/palette-item.ts";
import { fileItems } from "./file-items.ts";
import { listingKey, listRequest } from "./folder-listing-key.ts";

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
  source: FileSource | null;
  /* when the shown list arrived, in ms; 0 before any */
  updatedAt: number;
  refreshing: boolean;
  load: FilesLoad;
  retry(): void;
};

export type FolderFilesState = { items: readonly PaletteItem[]; load: FilesLoad; retry(): void };

/* the server keeps listings briefly; reopen reuses */
const FRESH_MS = 20_000;

/* one cached listing per chat: palette and @ share it */
export function useFolderListing(
  conversationId: string | null,
  wanted: boolean,
  rootId: RootId = null,
): FolderListing {
  const session = useAppSession();
  const client = useQueryClient();
  const queryKey = listingKey(session.environment.key, conversationId ?? "", rootId);
  const query = useQuery({
    queryKey,
    queryFn: async (): Promise<FolderFiles> => {
      const hadData = client.getQueryData(queryKey) !== undefined;
      const result = await session.api.listFiles(
        conversationId ?? "",
        listRequest(rootId, hadData),
      );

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
    source: query.data?.source ?? null,
    updatedAt: query.dataUpdatedAt,
    refreshing: query.isFetching,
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
