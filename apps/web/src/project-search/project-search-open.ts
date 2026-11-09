import type { QueryClient } from "@tanstack/react-query";

import type { FolderFiles } from "../contract/workspace/folder-files-contract.ts";
import { listingKey } from "../files/folder-listing-key.ts";
import type { FileRef } from "../file-links/file-link-scan.ts";
import type { OpenHow } from "./project-search-keys.ts";
import { insertSnippet, type FlatHit } from "./project-search-model.ts";

export type OpenContext = {
  /* the hit's folder path; null until its listing loads */
  root: string | null;
  openFile(path: string, line: number | null, rootId?: string): void;
  insert(snippet: string): void;
  /* message to show; null once editor was asked */
  openInEditor(ref: FileRef, rootId?: string): Promise<string | null>;
};

/* the acted-on hit's folder, never the active row's */
export function hitRoot(
  hit: FlatHit,
  chatRoot: string,
  rootOf: (rootId: string) => string | null,
): string | null {
  return hit.rootId === undefined ? chatRoot : rootOf(hit.rootId);
}

/* null until that reference folder's listing loads */
export function rootLookup(
  client: QueryClient,
  envKey: string,
  conversationId: string,
): (rootId: string) => string | null {
  return (rootId) =>
    client.getQueryData<FolderFiles>(listingKey(envKey, conversationId, rootId))?.root ?? null;
}

/* a snippet path opens at its own line */
export function openLinked(ref: FileRef, openFile: OpenContext["openFile"]): void {
  openFile(ref.path, ref.line);
}

export async function runOpen(
  how: OpenHow,
  hit: FlatHit,
  ctx: OpenContext,
): Promise<string | null> {
  switch (how) {
    case "viewer": {
      ctx.openFile(hit.path, hit.line, hit.rootId);
      return null;
    }
    case "insert": {
      const snippet = insertSnippet(hit, ctx.root);

      if (snippet === null) {
        return "Still loading the folder. Try again in a moment.";
      }

      ctx.insert(snippet);
      return null;
    }
    case "editor": {
      return ctx.openInEditor(
        { path: hit.path, line: hit.line, endLine: null, column: null },
        hit.rootId,
      );
    }
  }
}
