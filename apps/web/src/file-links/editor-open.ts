import type { ApiResult } from "../api/api-result.ts";
import type { FileText } from "../contract/workspace/folder-files-contract.ts";
import type { CopyResult } from "../markdown/blocks/markdown-copy.ts";
import type { SettingStorage } from "../settings/device-storage.ts";
import { shellPart } from "../shell/shell-bridge.ts";
import { readEditor, siteFor } from "./editor-preferences.ts";
import { checkInsideFolder } from "./editor-gate.ts";
import { editorUrl, type EditorId } from "./editor-url.ts";
import { listInstalledEditors, shownChoice } from "./open-in/editor-installed.ts";
import { refLabel, type FileRef } from "./file-link-scan.ts";

export type EditorOpenInput = {
  envKey: string;
  /* null until the file list loads */
  root: string | null;
  ref: FileRef;
  /* picked once; saved choice stays */
  editor?: EditorId;
  storage: SettingStorage | null;
  read(path: string): Promise<ApiResult<FileText>>;
  navigate(url: string): void;
  copy(text: string): Promise<CopyResult>;
};

async function copyPath(input: EditorOpenInput, root: string, lead: string): Promise<string> {
  const copied = await input.copy(refLabel({ ...input.ref, path: `${root}/${input.ref.path}` }));

  return copied.kind === "copied" ? `${lead}Copied the path.` : `${lead}Could not copy the path.`;
}

/* message to show; null once editor was asked */
export async function openFileInEditor(input: EditorOpenInput): Promise<string | null> {
  const { root, ref, storage } = input;

  if (root === null) {
    return "Still loading the file list. Try again in a moment.";
  }

  const editor = input.editor ?? shownChoice(readEditor(storage), await listInstalledEditors());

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

  openEditorUrl(built.url, root, input.navigate);

  return null;
}

type ShellEditor = { open(url: string, root: string): Promise<void> };

/* desktop app checks the path; browsers navigate */
export function openEditorUrl(url: string, root: string, navigate: (url: string) => void): void {
  const editor = shellPart<ShellEditor>("editor", ["open"]);

  if (editor === null) {
    navigate(url);

    return;
  }

  editor.open(url, root).catch((error: unknown) => console.warn("cannot open the editor", error));
}
