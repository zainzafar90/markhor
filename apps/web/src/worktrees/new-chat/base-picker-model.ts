import type { BaseCandidate, BaseList } from "../../contract/git/worktree-base-contract.ts";

export type BaseSection = {
  id: "shortcut" | "local" | "remote";
  title: string;
  rows: BaseCandidate[];
};

/* the current branch; on a detached head, the default branch */
export function initialBase(list: BaseList): string | null {
  return list.current ?? list.default_branch ?? list.bases[0]?.name ?? null;
}

function matches(base: BaseCandidate, query: string): boolean {
  return base.name.toLowerCase().includes(query.trim().toLowerCase());
}

/* shortcut: the default branch, once, outside the lists */
export function baseSections(list: BaseList, query: string): BaseSection[] {
  const found = list.bases.filter((base) => matches(base, query));
  const shortcut = found.filter((base) => base.is_default && base.kind === "local");
  const rest = found.filter((base) => !shortcut.includes(base));
  const sections: BaseSection[] = [
    { id: "shortcut", title: "Default branch", rows: shortcut },
    { id: "local", title: "Local branches", rows: rest.filter((base) => base.kind === "local") },
    { id: "remote", title: "Remote branches", rows: rest.filter((base) => base.kind === "remote") },
  ];

  return sections.filter((section) => section.rows.length > 0);
}

export function baseNote(list: BaseList): string | null {
  return list.detached ? "HEAD is detached, so pick a branch to start from." : null;
}
