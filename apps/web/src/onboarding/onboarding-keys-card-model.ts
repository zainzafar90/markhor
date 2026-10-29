import type { Hint } from "../shortcuts/shortcut-hint.ts";

export type KeyRow = { cap: string; what: string };

export type KeyHints = {
  jump: Hint | null;
  nextUp: Hint | null;
  palette: Hint | null;
};

/* the first jump key stands for the whole run, one to six */
export function jumpCap(hint: Hint): string {
  return hint.cap.replace(/1$/, "1–6");
}

/* the four keys, read from the live bindings; an unassigned key is left out */
export function keyRows(hints: KeyHints): KeyRow[] {
  const rows: (KeyRow | null)[] = [
    hints.jump && { cap: jumpCap(hints.jump), what: "Open a Deck card" },
    hints.nextUp && { cap: hints.nextUp.cap, what: "Next chat that needs you" },
    { cap: "Space", what: "Peek at a card" },
    hints.palette && { cap: hints.palette.cap, what: "Search every chat" },
  ];

  return rows.filter((row) => row !== null);
}
