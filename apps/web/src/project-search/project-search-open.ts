import type { FileRef } from "../file-links/file-link-scan.ts";
import type { OpenHow } from "./project-search-keys.ts";
import { insertSnippet, type FlatHit } from "./project-search-model.ts";

export type OpenContext = {
  openFile(path: string, line: number): void;
  insert(snippet: string): void;
  /* message to show; null once editor was asked */
  openInEditor(ref: FileRef): Promise<string | null>;
};

export async function runOpen(
  how: OpenHow,
  hit: FlatHit,
  ctx: OpenContext,
): Promise<string | null> {
  switch (how) {
    case "viewer": {
      ctx.openFile(hit.path, hit.line);
      return null;
    }
    case "insert": {
      ctx.insert(insertSnippet(hit));
      return null;
    }
    case "editor": {
      return ctx.openInEditor({ path: hit.path, line: hit.line, endLine: null, column: null });
    }
  }
}
