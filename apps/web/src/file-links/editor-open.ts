import type { ApiResult } from "../api/markhor-api.ts";
import type { FileText } from "../contract/workspace/folder-files-contract.ts";
import type { CopyResult } from "../markdown/blocks/markdown-copy.ts";
import type { SettingStorage } from "../settings/device-storage.ts";
import { readEditor, siteFor } from "./editor-preferences.ts";
import { checkInsideFolder } from "./editor-gate.ts";
import { editorUrl } from "./editor-url.ts";
import { refLabel, type FileRef } from "./file-link-scan.ts";

export type EditorOpenInput = {
  envKey: string;
  /* the chat's absolute folder; null until the file list loads */
  root: string | null;
  ref: FileRef;
  storage: SettingStorage | null;
  read(path: string): Promise<ApiResult<FileText>>;
  navigate(url: string): void;
  copy(text: string): Promise<CopyResult>;
};

async function copyPath(input: EditorOpenInput, root: string, lead: string): Promise<string> {
  const copied = await input.copy(refLabel({ ...input.ref, path: `${root}/${input.ref.path}` }));

  return copied.kind === "copied" ? `${lead}Copied the path.` : `${lead}Could not copy the path.`;
}

/* a message to show, or null once the editor was asked to open */
export async function openFileInEditor(input: EditorOpenInput): Promise<string | null> {
  const { root, ref, storage } = input;

  if (root === null) {
    return "Still loading the file list. Try again in a moment.";
  }

  const editor = readEditor(storage);

  if (editor === "none") {
    return copyPath(input, root, "");
  }

  const site = siteFor(storage, input.envKey);

  if (site.kind === "needs-host") {
    return copyPath(input, root, "Set an SSH host for this server in Settings. ");
  }

  const verdict = checkInsideFolder(await input.read(ref.path));

  if (verdict.kind === "refused") {
    return verdict.message;
  }

  const built = editorUrl({ editor, site, root, ref });

  if (built.kind === "refused") {
    return `Cannot open in the editor: ${built.reason}.`;
  }

  input.navigate(built.url);

  return null;
}
