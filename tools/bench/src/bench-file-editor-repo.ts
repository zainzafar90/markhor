import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { withDataDir } from "./bench-data-dir.ts";
import { makeRepo } from "./bench-repo.ts";

const PLAIN_FILES = 40;
const RACE_FILES = 20;
const BIG_BYTES = 1_040_000;
const MID_BYTES = 100 * 1024;
const RICH_BYTES = 50 * 1024;

export type EditorRepo = {
  dir: string;
  /* just under the 1 MiB edit cap */
  big: string;
  /* 100 KiB: the save round trip */
  mid: string;
  rich: string;
  /* one small file per conflict race */
  races: string[];
};

function sourceText(bytes: number, tag: string): string {
  const lines: string[] = [];
  let size = 0;

  for (let line = 0; size < bytes; line += 1) {
    const text = `export const value_${tag}_${line} = compute(item_${line}, "${tag}"); // handler\n`;

    lines.push(text);
    size += text.length;
  }

  return lines.join("");
}

export async function withEditorRepo<T>(use: (repo: EditorRepo) => Promise<T>): Promise<T> {
  return withDataDir(async (dir) => {
    console.log("bench: S32 writing the editor repo");
    await makeRepo(dir, PLAIN_FILES);
    await mkdir(join(dir, "edit"));

    const races = Array.from({ length: RACE_FILES }, (_, at) => `edit/race-${at}.ts`);
    const files: [string, string][] = [
      ["edit/big.ts", sourceText(BIG_BYTES, "big")],
      ["edit/mid.ts", sourceText(MID_BYTES, "mid")],
      ["edit/rich.ts", sourceText(RICH_BYTES, "rich")],
      ...races.map((path): [string, string] => [path, `export const race = ${path.length};\n`]),
    ];

    await Promise.all(files.map(([path, text]) => writeFile(join(dir, path), text)));

    return use({ dir, big: "edit/big.ts", mid: "edit/mid.ts", rich: "edit/rich.ts", races });
  });
}
