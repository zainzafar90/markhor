import { useEffect, useId, useRef, useState, type ReactElement } from "react";

import { ModalDialog } from "../shell/modal-dialog.tsx";
import { isThemeFamily, THEME_FAMILIES, type ThemeFamily } from "./family/theme-family.ts";
import { ThemeBaseChoice } from "./theme-base-choice.tsx";
import { ThemeList } from "./theme-list.tsx";
import "../settings/page/settings-controls.css";
import { useThemeState } from "./use-theme-choice.ts";

/* picks apply at once; Close keeps current */
export function ThemeMoreDialog(props: { onClose(): void }): ReactElement {
  const searchId = useId();
  const familyId = useId();
  const state = useThemeState();
  const [query, setQuery] = useState("");
  const [family, setFamily] = useState<ThemeFamily | null>(null);
  const search = useRef<HTMLInputElement>(null);

  /* dialog opens after mount; focus waits a frame */
  useEffect(() => {
    const frame = requestAnimationFrame(() => search.current?.focus());

    return () => cancelAnimationFrame(frame);
  }, []);

  return (
    <ModalDialog title="More themes" onClose={props.onClose}>
      <ThemeBaseChoice state={state} />
      <div className="theme-filters">
        <label htmlFor={searchId} className="visually-hidden">
          Search themes
        </label>
        <input
          ref={search}
          id={searchId}
          type="search"
          className="settings-input theme-search"
          placeholder="Search themes"
          autoComplete="off"
          spellCheck={false}
          value={query}
          onChange={(event) => setQuery(event.target.value)}
        />
        <label htmlFor={familyId} className="visually-hidden">
          Colour family
        </label>
        <select
          id={familyId}
          className="settings-input theme-family"
          value={family ?? ""}
          onChange={(event) =>
            setFamily(isThemeFamily(event.target.value) ? event.target.value : null)
          }
        >
          <option value="">All colour families</option>
          {THEME_FAMILIES.map((name) => (
            <option key={name} value={name}>
              {name}
            </option>
          ))}
        </select>
      </div>
      <ThemeList state={state} query={query} family={family} />
    </ModalDialog>
  );
}
