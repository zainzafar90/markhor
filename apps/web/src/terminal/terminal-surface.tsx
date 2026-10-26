import { useEffect, useRef, useState, type ClipboardEvent, type ReactElement } from "react";

import { useLatest } from "../ui/use-latest.ts";
import { isTouchOnly } from "../file-links/touch-device.ts";
import { endedLabel } from "./terminal-copy.ts";
import { TerminalFindBar } from "./terminal-find-bar.tsx";
import { TerminalKeyBar } from "./terminal-keybar.tsx";
import { barKeyText, NO_MODS, toggleMod, type BarKey, type Mods } from "./terminal-keys.ts";
import { pasteText } from "./terminal-paste.ts";
import type { TerminalScreen } from "./terminal-xterm.ts";
import { useTerminalFind } from "./use-terminal-find.ts";
import { useTerminalLinks } from "./use-terminal-links.ts";
import { useTerminalScreen } from "./use-terminal-screen.ts";

/* one live shell: output goes straight to xterm, never through React */
export function TerminalSurface(props: {
  terminalId: string;
  onGone(): void;
  onOff(): void;
  onEnded(): void;
}): ReactElement {
  const screenRef = useRef<TerminalScreen | null>(null);
  const modsRef = useRef<Mods>(NO_MODS);
  const [mods, setMods] = useState<Mods>(NO_MODS);
  const [typing, setTyping] = useState(() => !isTouchOnly());
  const [pasteNote, setPasteNote] = useState<string | null>(null);
  const find = useTerminalFind(screenRef);
  const links = useTerminalLinks((url) => window.open(url, "_blank", "noopener,noreferrer"));
  const { hostRef, state, sendRaw } = useTerminalScreen({
    terminalId: props.terminalId,
    screenRef,
    links,
    getMods: () => modsRef.current,
    onModsUsed: () => setSticky(NO_MODS),
    onFind: find.show,
    onGone: props.onGone,
    onOff: props.onOff,
  });
  const { ready, link, ended, notice } = state;
  const onEnded = useLatest(props.onEnded);

  function setSticky(next: Mods): void {
    modsRef.current = next;
    setMods(next);
  }

  useEffect(() => {
    if (ended !== null) {
      onEnded.current();
    }
  }, [ended, onEnded]);

  useEffect(() => {
    if (ready) {
      screenRef.current?.setKeyboard(typing);
    }
  }, [typing, ready]);

  function onKey(key: BarKey): void {
    const text = barKeyText(key, modsRef.current, screenRef.current?.appCursor() ?? false);

    sendRaw(text);
    setSticky(NO_MODS);
  }

  function pasteInto(text: string): void {
    sendRaw(pasteText(text, screenRef.current?.bracketedPaste() ?? false));
  }

  function onPasteCapture(event: ClipboardEvent<HTMLDivElement>): void {
    event.preventDefault();
    event.stopPropagation();
    pasteInto(event.clipboardData.getData("text"));
  }

  async function onPasteButton(): Promise<void> {
    try {
      pasteInto(await navigator.clipboard.readText());
      setPasteNote(null);
    } catch {
      setPasteNote("The browser blocked reading the clipboard. Paste with the keyboard instead.");
    }
  }

  return (
    <section className="terminal-surface" aria-label="Terminal">
      {link !== "connected" && (
        <p className="terminal-note" role="status">
          {link === "offline"
            ? "Offline: waiting for the connection."
            : "Reconnecting: the machine may be offline or asleep."}
        </p>
      )}
      {(notice ?? pasteNote) && (
        <p className="terminal-note terminal-note-error" role="alert">
          {notice ?? pasteNote}
        </p>
      )}
      {find.open && <TerminalFindBar find={find} />}
      <div ref={hostRef} className="terminal-host" onPasteCapture={onPasteCapture} />
      {ended && (
        <p className="terminal-note" role="status">
          {endedLabel(ended)}
        </p>
      )}
      <TerminalKeyBar
        mods={mods}
        typing={typing}
        onKey={onKey}
        onToggleMod={(which) => setSticky(toggleMod(modsRef.current, which))}
        onPaste={() => void onPasteButton()}
        onToggleTyping={() => {
          setTyping(!typing);
          screenRef.current?.focus();
        }}
      />
    </section>
  );
}
