import type { ProjectScript } from "../contract/workspace/project-script-contract.ts";

/* mirrors the server; the server still decides */
export const MAX_SCRIPTS = 20;
export const MAX_NAME_LENGTH = 32;
export const MAX_TIMEOUT_SECS = 24 * 60 * 60;
export const DEFAULT_TIMEOUT_SECS = 600;

const NAME = /^[a-z0-9][a-z0-9-]*$/;

/* the editor keeps timeouts as typed text */
export type ScriptDraft = { name: string; command: string; timeout: string };

export function draftOf(script: ProjectScript): ScriptDraft {
  return { name: script.name, command: script.command, timeout: String(script.timeout_secs) };
}

/* edits made while saving are kept, not cleared */
export function editsAfterSave(
  current: ScriptDraft[] | null,
  sent: ScriptDraft[] | null,
): ScriptDraft[] | null {
  return current === sent ? null : current;
}

export function scriptProblem(draft: ScriptDraft): string | null {
  if (!NAME.test(draft.name) || draft.name.length > MAX_NAME_LENGTH) {
    return `Names are 1 to ${MAX_NAME_LENGTH} of a-z, 0-9 and -.`;
  }

  if (draft.command.trim() === "") {
    return `${draft.name} needs a command.`;
  }

  const timeout = Number(draft.timeout);

  if (!Number.isInteger(timeout) || timeout < 1 || timeout > MAX_TIMEOUT_SECS) {
    return `${draft.name} needs a timeout of 1 to ${MAX_TIMEOUT_SECS} seconds.`;
  }

  return null;
}

export type ScriptsCheck = { ok: true; scripts: ProjectScript[] } | { ok: false; problem: string };

export function checkDrafts(drafts: readonly ScriptDraft[]): ScriptsCheck {
  if (drafts.length > MAX_SCRIPTS) {
    return { ok: false, problem: `A project has at most ${MAX_SCRIPTS} scripts.` };
  }

  const names = new Set<string>();

  for (const draft of drafts) {
    const problem = scriptProblem(draft);

    if (problem !== null) {
      return { ok: false, problem };
    }

    if (names.has(draft.name)) {
      return { ok: false, problem: `Two scripts are named ${draft.name}.` };
    }

    names.add(draft.name);
  }

  return {
    ok: true,
    scripts: drafts.map((draft) => ({
      name: draft.name,
      command: draft.command,
      timeout_secs: Number(draft.timeout),
    })),
  };
}
