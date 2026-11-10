import { bucketProjects, type UserSection } from "../../sidebar/sidebar-sections.ts";
import type { ProjectGroup, SidebarGroups } from "../sidebar-groups.ts";
import type { SidebarFolds, SidebarItem } from "../sidebar-items.ts";
import { sectionRows } from "./sidebar-row-items.ts";

export const sectionFoldKey = (id: string): string => `usersection:${id}`;

function neighbours(
  keys: readonly string[],
  index: number,
): { up: string | null; down: string | null } {
  return { up: keys[index - 1] ?? null, down: keys[index + 1] ?? null };
}

function projectLines(
  projects: readonly ProjectGroup[],
  folds: SidebarFolds,
  section: UserSection | null,
): SidebarItem[] {
  const keys = projects.map((group) => group.key);

  return projects.flatMap((group, index): SidebarItem[] => {
    const collapsed = folds.collapsed.has(group.key);
    const head: SidebarItem = {
      kind: "project",
      key: `project:${group.key}`,
      group,
      collapsed,
      ...(section !== null ? { inSection: true as const } : {}),
      move: neighbours(keys, index),
    };

    return collapsed ? [head] : [head, ...sectionRows(group.key, group, folds, true)];
  });
}

/* sections lead; their projects fold under them */
export function projectItems(
  groups: SidebarGroups,
  folds: SidebarFolds,
  sections: readonly UserSection[],
): SidebarItem[] {
  const ids = sections.map((section) => section.id);

  return bucketProjects(groups.projects, sections).flatMap((bucket): SidebarItem[] => {
    const { section } = bucket;

    if (section === null) {
      return projectLines(bucket.projects, folds, null);
    }

    const collapsed = folds.collapsed.has(sectionFoldKey(section.id));
    const head: SidebarItem = {
      kind: "section",
      key: `section:${section.id}`,
      section,
      count: bucket.projects.length,
      collapsed,
      move: neighbours(ids, ids.indexOf(section.id)),
    };

    return collapsed ? [head] : [head, ...projectLines(bucket.projects, folds, section)];
  });
}
