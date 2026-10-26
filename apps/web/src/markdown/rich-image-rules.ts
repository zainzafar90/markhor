import { resolveFileRef, type FileIndex } from "../file-links/file-link-scan.ts";

/* the host a tap would contact, or null when nothing may load */
export function remoteHost(href: string): string | null {
  if (!URL.canParse(href)) {
    return null;
  }

  const url = new URL(href);

  return url.protocol === "https:" ? url.hostname : null;
}

export type LocalImageContext = {
  /* false outside an open chat */
  links: boolean;
  /* null until the chat's file list has loaded */
  index: FileIndex | null;
  /* the server can read images */
  canRead: boolean;
};

export type LocalImagePlan =
  | { kind: "label" }
  | { kind: "waiting" }
  | { kind: "not_found"; path: string }
  | { kind: "read"; path: string };

/* only a path in the chat's file list is ever read */
export function localImagePlan(context: LocalImageContext, path: string): LocalImagePlan {
  if (!context.links || !context.canRead) {
    return { kind: "label" };
  }

  if (context.index === null) {
    return { kind: "waiting" };
  }

  const listed = resolveFileRef(path, context.index)?.path;

  return listed === undefined ? { kind: "not_found", path } : { kind: "read", path: listed };
}
