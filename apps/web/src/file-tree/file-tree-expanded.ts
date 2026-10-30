import type { SettingStorage } from "../settings/device-storage.ts";
import { readKey, writeKey } from "../settings/device-setting-store.ts";
import type { FileTree } from "./file-tree-build.ts";
import { remapExpanded } from "./file-tree-expansion.ts";

/* open folders kept per chat; the rest are forgotten */
export const MAX_STORED = 2_000;

const KEY_PREFIX = "markhor.file-tree.";

export function fileTreeServerPrefix(envKey: string): string {
  return `${KEY_PREFIX}${envKey}:`;
}

export function fileTreeStorageKey(chatKey: string): string {
  return KEY_PREFIX + chatKey;
}

function stringList(value: unknown): string[] {
  if (!Array.isArray(value)) {
    return [];
  }

  return value.filter((entry): entry is string => typeof entry === "string");
}

function parseList(text: string | null): string[] {
  if (text === null) {
    return [];
  }

  try {
    return stringList(JSON.parse(text));
  } catch {
    return [];
  }
}

/* folders gone from the listing are dropped */
export function readExpanded(
  storage: SettingStorage | null,
  chatKey: string,
  tree: FileTree,
): Set<string> {
  const stored = parseList(readKey(storage, fileTreeStorageKey(chatKey)));

  if (stored.length === 0) {
    return new Set();
  }

  return remapExpanded(tree, new Set(stored));
}

export function saveExpanded(
  storage: SettingStorage | null,
  chatKey: string,
  open: ReadonlySet<string>,
): boolean {
  const list = [...open].slice(0, MAX_STORED);

  return writeKey(
    storage,
    fileTreeStorageKey(chatKey),
    list.length === 0 ? null : JSON.stringify(list),
  );
}
