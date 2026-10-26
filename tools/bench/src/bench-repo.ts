import { execFile } from "node:child_process";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { promisify } from "node:util";

const run = promisify(execFile);
const PER_FOLDER = 10;
const FOLDERS_PER_PACKAGE = 50;
const GIT_TIMEOUT_MS = 900_000;

/* pkg-N/mod-M/file-K.ts, tracked by git like a real repo */
export function repoPaths(files: number): string[] {
  return Array.from({ length: files }, (_, at) => {
    const file = at % PER_FOLDER;
    const folder = Math.floor(at / PER_FOLDER);
    const pkg = Math.floor(folder / FOLDERS_PER_PACKAGE);

    return `pkg-${pkg}/mod-${folder % FOLDERS_PER_PACKAGE}/file-${file}.ts`;
  });
}

/* content gets the file's index; the repo is staged, not committed */
export async function makeRepo(
  dir: string,
  files: number,
  content: (at: number) => string = () => "export {};\n",
): Promise<string[]> {
  const paths = repoPaths(files);
  const folders = new Set(paths.map((path) => path.slice(0, path.lastIndexOf("/"))));

  for (const folder of folders) {
    await mkdir(join(dir, folder), { recursive: true });
  }

  for (let at = 0; at < paths.length; at += 500) {
    await Promise.all(
      paths
        .slice(at, at + 500)
        .map((path, offset) => writeFile(join(dir, path), content(at + offset))),
    );
  }

  const git = (args: string[]) => run("git", ["-C", dir, ...args], { timeout: GIT_TIMEOUT_MS });

  await git(["init", "-q"]);
  await git(["add", "-A"]);

  return paths;
}

/* queries a person might type: names, folders, both */
export function mentionQueries(paths: readonly string[], count: number): string[] {
  const step = Math.max(1, Math.floor(paths.length / count));

  return Array.from({ length: count }, (_, at) => {
    const path = paths[(at * step) % paths.length] ?? "file-1.ts";
    const [pkg = "", mod = "", file = ""] = path.split("/");

    switch (at % 3) {
      case 0: {
        return `${pkg}/${mod}`;
      }
      case 1: {
        return `${mod} ${file.slice(0, 6)}`;
      }
      default: {
        return `${pkg}/${mod}/${file.slice(0, 6)}`;
      }
    }
  });
}
