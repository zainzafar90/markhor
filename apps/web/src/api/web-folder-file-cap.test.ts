import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

import { FOLDER_FILE_CAPS } from "./web-folder-file-caps.ts";

const SRC = fileURLToPath(new URL("../", import.meta.url));
const GUIDE_FILES_PER_FOLDER = 15;

type FolderCount = { folder: string; files: number };

function countFolders(folder: string, root: string): FolderCount[] {
  const entries = readdirSync(folder, { withFileTypes: true });
  const files = entries.filter((entry) => entry.isFile()).length;
  const nested = entries
    .filter((entry) => entry.isDirectory())
    .flatMap((entry) => countFolders(`${folder}/${entry.name}`, root));

  return [{ folder: folder.slice(root.length) || ".", files }, ...nested];
}

test("no web source folder grows past its own cap", () => {
  const root = SRC.replace(/\/$/, "");
  const over = countFolders(root, root).filter(
    ({ folder, files }) => files > (FOLDER_FILE_CAPS[folder] ?? GUIDE_FILES_PER_FOLDER),
  );

  assert.deepEqual(over, []);
});
