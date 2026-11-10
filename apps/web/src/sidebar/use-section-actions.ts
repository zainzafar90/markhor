import { useMemo } from "react";

import { saveSections } from "./sidebar-section-store.ts";
import {
  addSection,
  assignProject,
  moveSection,
  nameProblem,
  removeSection,
  renameSection,
  type UserSection,
} from "./sidebar-sections.ts";
import type { DropPlace } from "./sidebar-sort.ts";

export type SectionActions = {
  create(): void;
  /* resolves to the problem, or null when saved */
  rename(id: string, name: string): Promise<string | null>;
  remove(id: string): void;
  move(id: string, target: string, place: DropPlace): void;
  assign(projectKey: string, sectionId: string | null): void;
};

function persist(next: readonly UserSection[]): void {
  if (!saveSections(next)) {
    console.warn("markhor: sidebar sections not saved");
  }
}

export function useSectionActions(sections: readonly UserSection[]): SectionActions {
  return useMemo(
    () => ({
      create: () => persist(addSection(sections, crypto.randomUUID())),
      rename: async (id, name) => {
        const problem = nameProblem(sections, name, id);

        if (problem === null) {
          persist(renameSection(sections, id, name));
        }

        return problem;
      },
      remove: (id) => persist(removeSection(sections, id)),
      move: (id, target, place) => persist(moveSection(sections, id, target, place)),
      assign: (projectKey, sectionId) => persist(assignProject(sections, projectKey, sectionId)),
    }),
    [sections],
  );
}
