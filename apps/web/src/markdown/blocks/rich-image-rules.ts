import { resolveFileRef, type FileIndex } from "../../file-links/file-link-scan.ts";

export function remoteHost(href: string): string | null {
  if (!URL.canParse(href)) {
    return null;
  }

  const url = new URL(href);

  return url.protocol === "https:" ? url.hostname : null;
}

type LocalImageContext = {
  /* false outside an open chat */
  links: boolean;
  /* null until the chat's file list has loaded */
  index: FileIndex | null;
  /* the server can read images */
  canRead: boolean;
};

type LocalImagePlan =
  | { kind: "label" }
  | { kind: "waiting" }
  | { kind: "not_found"; path: string }
  | { kind: "read"; path: string };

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

/* server vetted the path; no index */
export function directImagePlan(
  context: Pick<LocalImageContext, "links" | "canRead">,
  path: string,
): LocalImagePlan {
  return context.links && context.canRead ? { kind: "read", path } : { kind: "label" };
}
