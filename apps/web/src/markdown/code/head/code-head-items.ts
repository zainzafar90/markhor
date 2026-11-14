import type { MenuItem } from "../../../ui/menu.tsx";

export type CodeHeadActions = {
  run: (() => void) | null;
  terminal: (() => void) | null;
  numbered: boolean;
  wrap: boolean;
  toggleNumbered(): void;
  toggleWrap(): void;
};

/* phone head: the rest of the actions */
export function codeHeadItems(actions: CodeHeadActions): MenuItem[] {
  const items: MenuItem[] = [];

  if (actions.run !== null) {
    items.push({ id: "run", label: "Run", run: actions.run });
  }

  if (actions.terminal !== null) {
    items.push({ id: "terminal", label: "Terminal", run: actions.terminal });
  }

  items.push(
    {
      id: "numbers",
      label: "Line numbers",
      run: actions.toggleNumbered,
      checked: actions.numbered,
      checkbox: true,
    },
    { id: "wrap", label: "Wrap", run: actions.toggleWrap, checked: actions.wrap, checkbox: true },
  );

  return items;
}
