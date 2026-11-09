import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useMemo } from "react";

import { apiValue } from "../api/api-value.ts";
import { useAppSession } from "../app/app-context.tsx";
import type {
  FileSource,
  FolderFiles,
  RootId,
} from "../contract/workspace/folder-files-contract.ts";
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
  /* paths in files that are symlinks */
  links: ReadonlySet<string>;
  /* reference roots: files with uncommitted changes */
  changed: readonly string[];
  root: string | null;
  source: FileSource | null;
  /* arrival time in ms; 0 before any */
  updatedAt: number;
  refreshing: boolean;
  load: FilesLoad;
  retry(): void;
};

type FolderFilesState = { items: readonly PaletteItem[]; load: FilesLoad; retry(): void };

const NO_FILES: readonly string[] = [];

/* the server keeps listings briefly; reopen reuses */
const FRESH_MS = 20_000;

/* one listing per chat; palette and @ share */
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

      return apiValue(
        session,
        session.api.listFiles(conversationId ?? "", listRequest(rootId, hadData)),
      );
    },
    enabled: wanted && conversationId !== null,
    staleTime: FRESH_MS,
    retry: false,
  });
  const links = useMemo(() => new Set(query.data?.links), [query.data]);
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
    links,
    changed: query.data?.changed ?? NO_FILES,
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
