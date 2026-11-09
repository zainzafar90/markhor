import type { Harness } from "../../contract/agent/harness-contract.ts";
import type { ImportCandidate } from "../../contract/transfer/session-import-contract.ts";
import { HARNESS_LABEL } from "../../harness/harness-choice.ts";

export type ImportView =
  | { kind: "pending" }
  | { kind: "failed"; message: string }
  | { kind: "empty" }
  | { kind: "ready"; rows: readonly ImportCandidate[]; more: boolean };

export type ImportCopy = { label: string; note: string; action: string | null };

export function importable(rows: readonly ImportCandidate[]): ImportCandidate[] {
  return rows.filter((row) => row.project_id === null);
}

function agentNames(rows: readonly ImportCandidate[]): string {
  const harnesses = new Set<Harness>(rows.flatMap((row) => row.harnesses));
  const names = [...harnesses].map((harness) => HARNESS_LABEL[harness]);

  return names.join(" and ");
}

/* null below two accounts */
export function accountsLine(rows: readonly ImportCandidate[]): string | null {
  const labels = [...new Set(rows.flatMap((row) => row.accounts))];

  return labels.length > 1 ? `Accounts: ${labels.join(", ")}.` : null;
}

function readyCopy(rows: readonly ImportCandidate[], more: boolean): ImportCopy {
  const count = rows.length;
  const names = [`From ${agentNames(rows)} history.`, accountsLine(rows)]
    .filter((part) => part !== null)
    .join(" ");

  return {
    label: count === 1 ? "A folder your agents used" : "Folders your agents used",
    note: more ? `${names} Newest ${count} shown.` : names,
    action: count === 1 ? "Import 1 project" : `Import ${count} projects`,
  };
}

/* same row height in every state */
export function importCopy(view: ImportView): ImportCopy {
  switch (view.kind) {
    case "pending":
      return {
        label: "Looking through agent history",
        note: "This only reads file names and the start of each session.",
        action: null,
      };
    case "failed":
      return { label: "Could not read agent history", note: view.message, action: "Try again" };
    case "empty":
      return {
        label: "No other folders found",
        note: "Folders your agents worked in would show up here.",
        action: null,
      };
    case "ready":
      return readyCopy(view.rows, view.more);
  }
}
