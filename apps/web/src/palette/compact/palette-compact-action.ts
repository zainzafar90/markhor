import { paletteItem, type PaletteItem } from "../palette-item.ts";

function compactHint(chatOpen: boolean, refusal: string | null): string {
  if (!chatOpen) {
    return "Open a chat first";
  }

  return refusal ?? "";
}

/* refusal: why this chat cannot send yet */
export function compactActionItem(chatOpen: boolean, refusal: string | null): PaletteItem {
  return paletteItem(
    "action:compact-context",
    "Compact context",
    [],
    { kind: "action", action: "compact-context" },
    {
      disabled: !chatOpen || refusal !== null,
      keywords: "compact summarize context window tokens",
      hint: compactHint(chatOpen, refusal),
    },
  );
}
