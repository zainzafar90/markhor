import type { SettingStorage } from "../settings/device-storage.ts";
import { readKey, writeKey } from "../settings/device-setting-store.ts";
import type { FileTree } from "./file-tree-build.ts";

/* open folders kept per chat; the rest are forgotten */
export const MAX_STORED = 2_000;

const KEY_PREFIX = "zenro.file-tree.";

export function fileTreeServerPrefix(envKey: string): string {
  return `${KEY_PREFIX}${envKey}:`;
}

export function fileTreeStorageKey(chatKey: string): string {
  return KEY_PREFIX + chatKey;
}

function folderPaths(tree: FileTree): Set<string> {
  const found = new Set<string>();
  const stack = [...tree.root.children];

  for (let node = stack.pop(); node !== undefined; node = stack.pop()) {
    if (node.kind === "dir") {
      found.add(node.path);
      stack.push(...node.children);
    }
  }

  return found;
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

  const present = folderPaths(tree);

  return new Set(stored.filter((path) => present.has(path)));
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
