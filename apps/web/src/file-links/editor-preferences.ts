import { type SettingStorage } from "../markdown/code-run-setting.ts";
import { EDITORS, type EditorId, type EditorSite } from "./editor-url.ts";
import { isLocalEnvironment, suggestedSshHost } from "./editor-site.ts";

/* none: no editor, so a click copies the path */
export type EditorChoice = EditorId | "none";

export type EditorSiteChoice = EditorSite | { kind: "needs-host" };

export const DEFAULT_EDITOR: EditorChoice = "vscode";

const EDITOR_KEY = "zenro.editor";
const SSH_HOST_KEY = "zenro.editor.ssh-host";

function isChoice(value: string | null): value is EditorChoice {
  return value === "none" || EDITORS.some((editor) => editor === value);
}

function readKey(storage: SettingStorage | null, key: string): string | null {
  try {
    return storage?.getItem(key) ?? null;
  } catch {
    return null;
  }
}

function writeKey(storage: SettingStorage | null, key: string, value: string | null): boolean {
  if (storage === null) {
    return false;
  }

  try {
    if (value === null) {
      storage.removeItem(key);
    } else {
      storage.setItem(key, value);
    }

    return true;
  } catch {
    return false;
  }
}

/* unreadable or unknown storage means the default */
export function readEditor(storage: SettingStorage | null): EditorChoice {
  const stored = readKey(storage, EDITOR_KEY);

  return isChoice(stored) ? stored : DEFAULT_EDITOR;
}

export function saveEditor(storage: SettingStorage | null, choice: EditorChoice): boolean {
  return writeKey(storage, EDITOR_KEY, choice);
}

function hostKey(envKey: string): string {
  return `${SSH_HOST_KEY}:${envKey}`;
}

export function readSshHost(storage: SettingStorage | null, envKey: string): string | null {
  return readKey(storage, hostKey(envKey));
}

/* empty clears, so the pair url host applies again */
export function saveSshHost(storage: SettingStorage | null, envKey: string, host: string): boolean {
  const trimmed = host.trim();

  return writeKey(storage, hostKey(envKey), trimmed === "" ? null : trimmed);
}

export function siteFor(storage: SettingStorage | null, envKey: string): EditorSiteChoice {
  if (isLocalEnvironment(envKey)) {
    return { kind: "local" };
  }

  const host = readSshHost(storage, envKey) ?? suggestedSshHost(envKey);

  return host === "" ? { kind: "needs-host" } : { kind: "remote", host };
}
