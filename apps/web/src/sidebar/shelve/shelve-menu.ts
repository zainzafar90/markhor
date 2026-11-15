import type { MenuItem } from "../../ui/menu.tsx";
import { setKept } from "./shelve-keep-store.ts";

/* per-chat opt-out, kept on this device */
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
