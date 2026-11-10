import { paletteItem, type PaletteItem } from "../palette-item.ts";

export function captureActionItem(chatOpen: boolean): PaletteItem {
  return paletteItem(
    "action:capture-window",
    "Screenshot a window",
    [],
    { kind: "action", action: "capture-window" },
    {
      disabled: !chatOpen,
      keywords: "screenshot capture screen window image attach",
      hint: chatOpen ? "" : "Open a chat first",
    },
  );
}
