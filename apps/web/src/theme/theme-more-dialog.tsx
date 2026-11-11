import { useEffect, useId, useRef, useState, type ReactElement } from "react";

import { ModalDialog } from "../shell/modal-dialog.tsx";
import { SelectField } from "../ui/select-field.tsx";
import { isThemeFamily, THEME_FAMILIES, type ThemeFamily } from "./family/theme-family.ts";
import type { SelectChoice } from "../ui/select-choices.ts";
import { ThemeBaseChoice } from "./theme-base-choice.tsx";
import { ThemeList } from "./theme-list.tsx";
import "../settings/page/settings-controls.css";
import { useThemeState } from "./use-theme-choice.ts";

const FAMILY_CHOICES: readonly SelectChoice<string>[] = [
  { value: "", label: "All colour families" },
  ...THEME_FAMILIES.map((name) => ({ value: name, label: name })),
];

/* picks apply at once; Close keeps current */
export function ThemeMoreDialog(props: { onClose(): void }): ReactElement {
  const searchId = useId();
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
        <div className="theme-family">
          <SelectField
            label="Colour family"
            choices={FAMILY_CHOICES}
            value={family ?? ""}
            onChange={(next) => setFamily(isThemeFamily(next) ? next : null)}
          />
        </div>
      </div>
      <ThemeList state={state} query={query} family={family} />
    </ModalDialog>
  );
}
