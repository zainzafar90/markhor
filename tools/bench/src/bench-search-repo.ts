import { execFile } from "node:child_process";
import { promisify } from "node:util";

import { makeRepo } from "./bench-repo.ts";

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
  await makeRepo(dir, files, fileText);
  await run(
    "git",
    [
      "-C",
      dir,
      "-c",
      "user.name=bench",
      "-c",
      "user.email=bench@markhor.invalid",
      "commit",
      "-q",
      "-m",
      "init",
    ],
    { timeout: GIT_TIMEOUT_MS },
  );
}
