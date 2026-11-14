import { useLayoutEffect, useMemo, useReducer, useRef } from "react";

import type { PagePlayer } from "./page-player-context.ts";
import { playerReducer } from "./page-player-state.ts";

type PaneControls = { open(): void; close(): void };

export function usePagePlayerState(conversationId: string, controls: PaneControls): PagePlayer {
  const [playing, dispatch] = useReducer(playerReducer, null);
  const opener = useRef<HTMLElement | null>(null);
  const pane = useRef(controls);

  useLayoutEffect(() => {
    pane.current = controls;
  });

  return useMemo(
    () => ({
      conversationId,
      playing,
      play: (request, from) => {
        opener.current = from;
        dispatch({ kind: "play", request });
        pane.current.open();
      },
      close: () => {
        dispatch({ kind: "close" });
        pane.current.close();
      },
      reload: () => dispatch({ kind: "reload" }),
      retitle: (title) => dispatch({ kind: "retitle", title }),
      shown: (path, blockId) => dispatch({ kind: "shown", path, blockId }),
      returnFocus: () => {
        const target = opener.current;

        opener.current = null;

        if (target?.isConnected) {
          target.focus();
        }
      },
    }),
    [conversationId, playing],
  );
}
