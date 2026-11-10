import { sectionOf, type UserSection } from "../../sidebar/sidebar-sections.ts";
import type { SectionActions } from "../../sidebar/use-section-actions.ts";
import type { MenuItem } from "../../ui/menu.tsx";

export function sectionMenuItems(
  key: string,
  actions: SectionActions,
  sections: readonly UserSection[],
): MenuItem[] {
  const current = sectionOf(sections, key);
  const targets = sections
    .filter((section) => section.id !== current)
    .map((section) => ({
      id: `to-section-${section.id}`,
      label: `Move to ${section.name}`,
      run: () => actions.assign(key, section.id),
    }));

  return current === null
    ? targets
    : [
        ...targets,
        {
          id: "out-of-section",
          label: "Remove from section",
          run: () => actions.assign(key, null),
        },
      ];
}
