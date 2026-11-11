import type { ReactElement } from "react";

import { paletteNote, type NoteInput, type NoteRetry } from "./palette-note.ts";

function Hint(props: { keys: string; label: string }): ReactElement {
  return (
    <span className="palette-hint">
      <kbd className="kbd">{props.keys}</kbd> {props.label}
    </span>
  );
}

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
          <Hint keys="↑↓" label="move" />
          <Hint keys="↵" label="open" />
          <Hint keys="esc" label={menu === "root" ? "close" : "back"} />
          {menu === "root" && <Hint keys=">" label="actions" />}
        </p>
      </footer>
    </>
  );
}
