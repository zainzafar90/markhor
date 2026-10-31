import type { AppSession } from "../app/app-session.ts";
import { insertIntoComposer } from "../composer/composer-insert.ts";
import type { RootId } from "../contract/workspace/folder-files-contract.ts";
import { openFileInEditor } from "../file-links/editor-open.ts";
import { refLabel, type FileRef } from "../file-links/file-link-scan.ts";
import { deviceStorage } from "../settings/device-storage.ts";
import { copyText } from "../ui/browser-copy.ts";

/* a reference folder's file has no chat-relative name */
export function mentionPath(root: string | null, rootId: RootId, path: string): string {
  return rootId === null || root === null ? path : `${root.replace(/\/$/, "")}/${path}`;
}

export function insertPathMention(
  conversationId: string,
  mention: string,
  line: number | null,
): void {
  insertIntoComposer(
    conversationId,
    `\`${refLabel({ path: mention, line, endLine: null, column: null })}\``,
  );
}

/* a message to show, or null once the editor was asked to open */
export function openInEditor(input: {
  session: Pick<AppSession, "api">;
  envKey: string;
  conversationId: string;
  rootId: RootId;
  root: string | null;
  ref: FileRef;
}): Promise<string | null> {
  return openFileInEditor({
    envKey: input.envKey,
    root: input.root,
    ref: input.ref,
    storage: deviceStorage(),
    read: (path) => input.session.api.readFile(input.conversationId, path, input.rootId),
    navigate: (url) => window.location.assign(url),
    copy: copyText,
  });
}
