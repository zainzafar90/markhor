import { useCallback, useState } from "react";

import { useActionHotkey } from "../../shortcuts/use-action-hotkey.ts";

export function usePaletteOpen(): { open: boolean; show(): void; hide(): void } {
  const [open, setOpen] = useState(false);
  const show = useCallback(() => setOpen(true), []);
  const hide = useCallback(() => setOpen(false), []);

  useActionHotkey("palette.open", show);

  return { open, show, hide };
}
