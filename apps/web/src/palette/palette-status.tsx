import type { ReactElement } from "react";

import { paletteNote, type NoteInput, type NoteRetry } from "./palette-note.ts";

/* one polite live line above the key hints */
export function PaletteStatus(props: {
  input: NoteInput;
  onRetry(what: NoteRetry): void;
}): ReactElement {
  const note = paletteNote(props.input);
  const { menu } = props.input;
  const retry = note?.retry ?? null;

  return (
    <>
      <p className="palette-notice" aria-live="polite" hidden={note === null}>
        {note?.text}
        {retry !== null && (
          <button type="button" className="link-button" onClick={() => props.onRetry(retry)}>
            Try again
          </button>
        )}
      </p>
      <footer className="palette-foot">
        <p className="palette-keys" aria-hidden="true">
          <kbd className="kbd">↑↓</kbd> move <kbd className="kbd">↵</kbd> open{" "}
          <kbd className="kbd">esc</kbd> {menu === "root" ? "close" : "back"}{" "}
          {menu === "root" && (
            <>
              <kbd className="kbd">&gt;</kbd> actions
            </>
          )}
        </p>
      </footer>
    </>
  );
}
