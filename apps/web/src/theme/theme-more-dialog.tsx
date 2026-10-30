import { useId, useState, type ReactElement } from "react";

import { ModalDialog } from "../shell/modal-dialog.tsx";
import { ThemeList } from "./theme-list.tsx";
import "../settings/page/settings-controls.css";
import { useThemeState } from "./use-theme-choice.ts";

/* picks apply at once; Close keeps the one you are on */
export function ThemeMoreDialog(props: { onClose(): void }): ReactElement {
  const searchId = useId();
  const state = useThemeState();
  const [query, setQuery] = useState("");

  return (
    <ModalDialog title="More themes" onClose={props.onClose}>
      <label htmlFor={searchId} className="visually-hidden">
        Search themes
      </label>
      <input
        id={searchId}
        type="search"
        className="settings-input theme-search"
        placeholder="Search themes"
        autoComplete="off"
        spellCheck={false}
        autoFocus
        value={query}
        onChange={(event) => setQuery(event.target.value)}
      />
      <ThemeList state={state} query={query} />
    </ModalDialog>
  );
}
