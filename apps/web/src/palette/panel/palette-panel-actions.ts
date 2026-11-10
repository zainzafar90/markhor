import { paletteItem, type PaletteItem } from "../palette-item.ts";

export type PanelAvailability = "open" | "closed" | "unavailable";

export type PanelKeys = Partial<Record<"terminal" | "diff" | "preview" | "files", string>>;

const TABS = [
  ["terminal", "Toggle terminal", "shell console command line"],
  ["diff", "Toggle diff", "diff git review edits"],
  ["preview", "Toggle preview", "browser dev server page"],
  ["files", "Toggle files", "tree editor folder"],
] as const;

/* need an open chat, like the session panel */
export function panelTabItems(panel: PanelAvailability, keys: PanelKeys = {}): PaletteItem[] {
  const chatOpen = panel !== "unavailable";

  return TABS.map(([tab, label, keywords]) =>
    paletteItem(
      `action:tab-${tab}`,
      label,
      [],
      { kind: "action", action: `tab-${tab}` },
      { disabled: !chatOpen, keywords, hint: chatOpen ? (keys[tab] ?? "") : "Open a chat first" },
    ),
  );
}
