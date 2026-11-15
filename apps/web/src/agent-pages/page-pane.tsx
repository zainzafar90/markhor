import { useEffect, useState, type KeyboardEvent, type ReactElement } from "react";

import { PageFrame } from "./page-frame.tsx";
import { PageHead } from "./page-head.tsx";
import { usePagePlayer } from "./page-player-context.ts";
import { MOBILE_SHELL_NOTE, canPlayPagesHere, pageLeakNote } from "./page-shell-gate.ts";
import { inDesktopApp } from "../shell/shell-bridge.ts";
import { usePageLink } from "./link/use-page-link.ts";
import "./page-pane.css";

export function PagePane(props: { conversationId: string }): ReactElement | null {
  const player = usePagePlayer();
  const playing = player?.playing ?? null;
  const shown = playing !== null && playing.conversationId === props.conversationId;
  const path = shown ? playing.path : "";
  const playable = canPlayPagesHere();
  const leak = playable ? pageLeakNote(navigator.userAgent, inDesktopApp()) : null;
  const { state, remint } = usePageLink(props.conversationId, path, shown && playable, true);
  const [full, setFull] = useState(false);
  const title = state.kind === "ready" ? state.link.title : (playing?.title ?? "");
  const linkTitle = state.kind === "ready" ? state.link.title : "";
  const retitle = player?.retitle;

  useEffect(() => {
    if (linkTitle !== "") {
      retitle?.(linkTitle);
    }
  }, [linkTitle, retitle]);

  if (player === null || !shown) {
    return null;
  }

  function close(): void {
    player?.close();
    requestAnimationFrame(() => player?.returnFocus());
  }

  function onKeyDown(event: KeyboardEvent): void {
    if (event.key !== "Escape" || event.defaultPrevented) {
      return;
    }

    event.preventDefault();

    if (full) {
      setFull(false);
    } else {
      close();
    }
  }

  return (
    <section className="page-pane" data-full={full ? "" : undefined} onKeyDown={onKeyDown}>
      <PageHead
        focusKey={path}
        title={title}
        full={full}
        onReload={player.reload}
        onToggleFull={() => setFull(!full)}
        onClose={close}
      />
      {leak !== null && <p className="page-leak">{leak}</p>}
      <div className="page-body">
        {!playable && <p className="page-note">{MOBILE_SHELL_NOTE}</p>}
        {playable && state.kind === "ready" && (
          <PageFrame src={state.link.playUrl} title={title} reloads={playing.reloads} />
        )}
        {state.kind === "failed" && (
          <p className="page-note" role="alert">
            Page not available. {state.message}
            <button type="button" className="page-retry" onClick={remint}>
              Try again
            </button>
          </p>
        )}
        {playable && (state.kind === "loading" || state.kind === "idle") && (
          <p className="page-note" aria-busy="true">
            Opening page
          </p>
        )}
      </div>
    </section>
  );
}
