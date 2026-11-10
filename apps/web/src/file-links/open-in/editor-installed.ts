import { shellPart } from "../../shell/shell-bridge.ts";
import { EDITORS, type EditorId } from "../editor-url.ts";
import type { EditorChoice } from "../editor-preferences.ts";

/* null: cannot tell, so every editor is offered */
export type InstalledEditors = readonly EditorId[] | null;

type ShellProbe = { installed(): Promise<unknown> };

let probed: Promise<InstalledEditors> | null = null;

function knownIds(value: unknown): InstalledEditors {
  if (!Array.isArray(value)) {
    return null;
  }

  return EDITORS.filter((editor) => value.includes(editor));
}

async function probe(): Promise<InstalledEditors> {
  const shell = shellPart<{ installed: ShellProbe["installed"] }>("editor", ["installed"]);

  if (shell === null) {
    return null;
  }

  try {
    return knownIds(await shell.installed());
  } catch (error) {
    console.warn("cannot list installed editors", error);

    return null;
  }
}

/* asked once; a failed ask retries */
export function listInstalledEditors(): Promise<InstalledEditors> {
  probed ??= probe().then((found) => {
    if (found === null) {
      probed = null;
    }

    return found;
  });

  return probed;
}

export function offeredEditors(installed: InstalledEditors): readonly EditorId[] {
  return installed ?? EDITORS;
}

/* gone editor shows first found */
export function shownChoice(saved: EditorChoice, installed: InstalledEditors): EditorChoice {
  if (saved === "none" || installed === null || installed.includes(saved)) {
    return saved;
  }

  return installed[0] ?? "none";
}
