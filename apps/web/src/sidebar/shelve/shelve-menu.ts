import type { MenuItem } from "../../ui/menu.tsx";
import { setKept } from "./shelve-keep-store.ts";

/* T3's per-chat auto-settle opt-out, kept on this device */
export function keepMenuItem(row: { envKey: string; id: string }, kept: boolean): MenuItem {
  return {
    id: "keep-on-deck",
    label: kept ? "Allow shelving" : "Keep on Deck",
    run: () => {
      if (!setKept(row, !kept)) {
        console.warn("markhor: keep on deck not saved");
      }
    },
  };
}
