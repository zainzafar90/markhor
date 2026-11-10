import type { ProjectScript } from "../../contract/workspace/project-script-contract.ts";
import type { ProjectFile } from "./project-file-contract.ts";

export type FileScriptRow = { script: ProjectScript; note: string };

const SHADOWED = "Same name as a saved script. The saved one is used.";
const UNUSED = "Shown for reference. Not run yet.";

/* the server runs only the saved list; the file is read-only */
export function fileScriptRows(
  file: ProjectFile,
  saved: readonly ProjectScript[],
): FileScriptRow[] {
  const taken = new Set(saved.map((script) => script.name));

  return file.scripts.map((script) => ({
    script,
    note: taken.has(script.name) ? SHADOWED : UNUSED,
  }));
}

export type FileView = { kind: "empty" } | { kind: "problem"; message: string } | { kind: "found" };

export function viewOf(file: ProjectFile): FileView {
  if (!file.found) {
    return { kind: "empty" };
  }

  return file.problem === null ? { kind: "found" } : { kind: "problem", message: file.problem };
}
