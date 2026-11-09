import type { FileRef } from "../file-links/file-link-scan.ts";
import type { OpenHow } from "./project-search-keys.ts";
import { insertSnippet, type FlatHit } from "./project-search-model.ts";

export type OpenContext = {
  openFile(path: string, line: number | null, rootId?: string): void;
  insert(snippet: string): void;
  /* message to show; null once editor was asked */
  openInEditor(ref: FileRef, rootId?: string): Promise<string | null>;
};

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
      ctx.insert(insertSnippet(hit));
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
