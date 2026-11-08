import type { FileRef } from "./file-link-scan.ts";

export const EDITORS = ["vscode", "cursor", "zed"] as const;

export type EditorId = (typeof EDITORS)[number];

/* local: this device runs the server; remote: ssh */
export type EditorSite = { kind: "local" } | { kind: "remote"; host: string };

type EditorUrlResult = { kind: "ok"; url: string } | { kind: "refused"; reason: string };

/* no leading dash, port, path or query */
const SSH_HOST = /^[A-Za-z0-9_][A-Za-z0-9._@-]*$/;

function refused(reason: string): EditorUrlResult {
  return { kind: "refused", reason };
}

function plainSegments(path: string): string[] | null {
  const parts = path.split("/");
  const plain = parts.every(
    (part) => part !== "" && part !== "." && part !== ".." && !/[\0\\]/.test(part),
  );

  return plain ? parts : null;
}

function position(ref: FileRef): string {
  if (ref.line === null) {
    return "";
  }

  return `:${ref.line}${ref.column === null ? "" : `:${ref.column}`}`;
}

/* built only from chat folder plus listed path */
export function editorUrl(input: {
  editor: EditorId;
  site: EditorSite;
  root: string;
  ref: FileRef;
}): EditorUrlResult {
  const { editor, site, root, ref } = input;
  const relative = plainSegments(ref.path);

  if (!root.startsWith("/") || root.includes("\0")) {
    return refused("the chat folder is not an absolute path");
  }

  if (relative === null) {
    return refused("the path leaves the chat folder");
  }

  /* editors read a trailing :N as position */
  if (ref.path.includes(":")) {
    return refused("the name has a colon, which an editor reads as a position");
  }

  if (site.kind === "remote" && !SSH_HOST.test(site.host)) {
    return refused("the SSH host is not valid");
  }

  const parts = [...root.split("/").filter((part) => part !== ""), ...relative];
  const absolute = `/${parts.map(encodeURIComponent).join("/")}`;

  if (site.kind === "local") {
    return { kind: "ok", url: `${editor}://file${absolute}${position(ref)}` };
  }

  if (editor === "zed") {
    return { kind: "ok", url: `zed://ssh/${site.host}${absolute}${position(ref)}` };
  }

  const remote = `${editor}://vscode-remote/ssh-remote+${site.host}`;

  /* bare remote path opens as a folder */
  return { kind: "ok", url: `${remote}${absolute}${position(ref) || ":1:1"}` };
}
