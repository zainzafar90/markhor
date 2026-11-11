import type { MenuItem } from "../../ui/menu.tsx";

export function deckCardActions(
  branch: string | null,
  onCopy: (branch: string) => void,
  onShelve: () => void,
): MenuItem[] {
  return [
    ...(branch === null
      ? []
      : [{ id: "copy-branch", label: "Copy branch name", run: () => onCopy(branch) }]),
    { id: "shelve", label: "Shelve", divided: true, run: onShelve },
  ];
}
