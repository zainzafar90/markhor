import { lazy, Suspense, useState, type ReactElement } from "react";

import { useActionHotkey } from "../shortcuts/use-action-hotkey.ts";
import type { DeckState } from "./use-deck-state.ts";

const DeckWall = lazy(() =>
  import("./deck-wall.tsx").then((module) => ({ default: module.DeckWall })),
);

/* ⇧⌘D toggles the wall; null deck: not shown, so the key is left alone */
export function DeckWallHost(props: {
  deck: DeckState | null;
  openId: string | null;
  now: number;
  onOpen(id: string): void;
}): ReactElement | null {
  const [open, setOpen] = useState(false);
  const { deck } = props;

  useActionHotkey("deck.wall", deck === null ? null : () => setOpen((was) => !was), {
    capture: true,
  });

  if (!open || deck === null) {
    return null;
  }

  return (
    <Suspense fallback={null}>
      <DeckWall
        cards={deck.deck.cards}
        openId={props.openId}
        now={props.now}
        onOpen={(id) => {
          setOpen(false);
          props.onOpen(id);
        }}
        onClose={() => setOpen(false)}
      />
    </Suspense>
  );
}
