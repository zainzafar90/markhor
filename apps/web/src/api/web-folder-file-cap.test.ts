import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const SRC = fileURLToPath(new URL("../", import.meta.url));
const MAX_FILES_PER_FOLDER = 157;

type FolderCount = { folder: string; files: number };

function countFolders(folder: string, root: string): FolderCount[] {
  const entries = readdirSync(folder, { withFileTypes: true });
  const files = entries.filter((entry) => entry.isFile()).length;
  const nested = entries
    .filter((entry) => entry.isDirectory())
    .flatMap((entry) => countFolders(`${folder}/${entry.name}`, root));

  return [{ folder: folder.slice(root.length) || ".", files }, ...nested];
}

test("no web source folder grows past the largest one left after the splits", () => {
  const over = countFolders(SRC.replace(/\/$/, ""), SRC.replace(/\/$/, "")).filter(
    ({ files }) => files > MAX_FILES_PER_FOLDER,
  );

  assert.deepEqual(over, []);
});
