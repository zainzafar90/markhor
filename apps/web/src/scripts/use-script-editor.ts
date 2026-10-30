import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useRef, useState } from "react";

import { failureMessage } from "../api/markhor-api.ts";
import type { AppSession } from "../app/app-session.ts";
import {
  checkDrafts,
  DEFAULT_TIMEOUT_SECS,
  draftOf,
  editsAfterSave,
  type ScriptDraft,
} from "./script-rules.ts";
import { projectScriptsQuery, scriptsKey } from "./script-queries.ts";

export type SaveState =
  | { kind: "idle" }
  | { kind: "saving" }
  | { kind: "saved" }
  | { kind: "failed"; message: string };

export type ScriptEditor = {
  /* null until the stored list loads */
  drafts: ScriptDraft[] | null;
  loadError: string | null;
  save: SaveState;
  change(at: number, patch: Partial<ScriptDraft>): void;
  add(): void;
  remove(at: number): void;
  submit(): void;
};

/* edits stay local until Save */
export function useScriptEditor(session: AppSession, projectId: string): ScriptEditor {
  const client = useQueryClient();
  const stored = useQuery(projectScriptsQuery(session, projectId));
  const [edited, setEdited] = useState<ScriptDraft[] | null>(null);
  const [save, setSave] = useState<SaveState>({ kind: "idle" });
  const latest = useRef(edited);
  const drafts = edited ?? stored.data?.map(draftOf) ?? null;
  const edit = (next: ScriptDraft[]): void => {
    latest.current = next;
    setEdited(next);
    setSave({ kind: "idle" });
  };

  async function submit(): Promise<void> {
    const checked = checkDrafts(drafts ?? []);

    if (!checked.ok) {
      setSave({ kind: "failed", message: checked.problem });
      return;
    }

    setSave({ kind: "saving" });

    const result = await session.api.setProjectScripts(projectId, { scripts: checked.scripts });

    if (result.kind !== "ok") {
      setSave({ kind: "failed", message: failureMessage(result, session.reportUnauthorized) });
      return;
    }

    client.setQueryData(scriptsKey(session.environment.key, projectId), result.value.scripts);

    const rest = editsAfterSave(latest.current, edited);

    latest.current = rest;
    setEdited(rest);
    setSave(rest === null ? { kind: "saved" } : { kind: "idle" });
  }

  return {
    drafts,
    loadError: stored.error?.message ?? null,
    save,
    change: (at, patch) =>
      edit((drafts ?? []).map((each, index) => (index === at ? { ...each, ...patch } : each))),
    add: () =>
      edit([...(drafts ?? []), { name: "", command: "", timeout: String(DEFAULT_TIMEOUT_SECS) }]),
    remove: (at) => edit((drafts ?? []).filter((_, index) => index !== at)),
    submit: () => void submit(),
  };
}
