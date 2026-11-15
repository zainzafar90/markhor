import type { MarkChange } from "../../contract/conversation/conversation-marks-contract.ts";
import type { MenuItem } from "../../ui/menu.tsx";

export function keepMenuItem(kept: boolean, mark: (change: MarkChange) => void): MenuItem {
  return {
    id: "keep-on-deck",
    label: kept ? "Allow shelving" : "Keep on Deck",
    run: () => mark({ mark: "keep_on_deck", keep_on_deck: !kept }),
  };
}
