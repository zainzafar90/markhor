import { execFile } from "node:child_process";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { promisify } from "node:util";

import { repoPaths } from "./bench-repo.ts";

const run = promisify(execFile);
const GIT_TIMEOUT_MS = 900_000;
export const COMMON = "compute";
export const RARE = "rarezzqx";

/* each file has the common word on every line; a few have the rare one */
function fileText(at: number): string {
  const lines = Array.from({ length: 12 }, (_, line) => {
    return `const value_${line} = ${COMMON}(item_${at}, ${line}); // handler for ${at}`;
  });

  if (at % 20_000 === 7) {
    lines.push(`const marker = "${RARE}";`);
  }

  return `${lines.join("\n")}\n`;
}

export async function writeRepo(dir: string, files: number): Promise<void> {
  const paths = repoPaths(files);

  for (const folder of new Set(paths.map((path) => path.slice(0, path.lastIndexOf("/"))))) {
    await mkdir(join(dir, folder), { recursive: true });
  }

  for (let at = 0; at < paths.length; at += 500) {
    await Promise.all(
      paths
        .slice(at, at + 500)
        .map((path, offset) => writeFile(join(dir, path), fileText(at + offset))),
    );
  }

  const git = (args: string[]) =>
    run(
      "git",
      ["-C", dir, "-c", "user.name=bench", "-c", "user.email=bench@zenro.invalid", ...args],
      {
        timeout: GIT_TIMEOUT_MS,
      },
    );

  await git(["init", "-q"]);
  await git(["add", "-A"]);
  await git(["commit", "-q", "-m", "init"]);
}
