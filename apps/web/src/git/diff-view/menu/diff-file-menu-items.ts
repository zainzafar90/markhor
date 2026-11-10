import type { MenuItem } from "../../../ui/menu.tsx";

export function diffMenuItems(input: {
  path: string;
  copy(): void;
  editor: (() => void) | null;
  viewed: { on: boolean; toggle(): void } | null;
}): MenuItem[] {
  const items: MenuItem[] = [{ id: "copy", label: "Copy path", run: input.copy }];

  if (input.editor !== null) {
    items.push({ id: "editor", label: "Open in editor", run: input.editor });
  }

  if (input.viewed !== null) {
    items.push({
      id: "viewed",
      label: input.viewed.on ? "Mark as not viewed" : "Mark as viewed",
      run: input.viewed.toggle,
    });
  }

  return items;
}
