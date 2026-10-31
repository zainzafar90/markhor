import { Suspense, useState, type ReactElement } from "react";

import { useActionHotkey } from "../../shortcuts/use-action-hotkey.ts";
import type { DeckState } from "../state/use-deck-state.ts";
import { lazyPane } from "../../ui/lazy-pane.tsx";

const DeckWall = lazyPane(
  () => import("./deck-wall.tsx"),
  (module) => module.DeckWall,
);

/* null deck: hidden, so leave the key alone */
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
