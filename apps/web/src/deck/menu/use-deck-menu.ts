import { useState } from "react";

export type MenuPoint = { x: number; y: number };

/* point null anchors to the card */
export type DeckMenuState = { point: MenuPoint | null } | null;

export type DeckMenuControl = {
  state: DeckMenuState;
  show(point: MenuPoint | null): void;
  hide(): void;
};

export function useDeckMenu(): DeckMenuControl {
  const [state, setState] = useState<DeckMenuState>(null);

  return { state, show: (point) => setState({ point }), hide: () => setState(null) };
}
