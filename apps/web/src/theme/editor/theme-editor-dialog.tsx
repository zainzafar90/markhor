import { useEffect, useId, useMemo, useRef, useState, type ReactElement } from "react";

import { ModalDialog } from "../../shell/modal-dialog.tsx";
import { BUILT_IN_THEMES, LIGHT_THEME } from "../theme-builtins.ts";
import { themeStore } from "../theme-store.ts";
import { useNamedThemes } from "../use-named-themes.ts";
import { useThemeState } from "../use-theme-choice.ts";
import { ThemeEditorFields } from "./theme-editor-fields.tsx";
import {
  contrastWarnings,
  draftFrom,
  draftName,
  draftTheme,
  MAX_LABEL,
  setRole,
  startTheme,
  type Draft,
} from "./theme-editor-model.ts";
import {
  exportFileName,
  exportThemeFile,
  MAX_THEME_FILE_BYTES,
  parseThemeFile,
} from "./theme-file.ts";
import { downloadText } from "./theme-file-download.ts";

const SAVE_ERROR = {
  full: "You have the most custom themes this device keeps. Delete one first.",
  "not-saved": "This device would not save the theme.",
} as const;

/* every change previews live; closing restores the choice */
export function ThemeEditorDialog(props: { onClose(): void }): ReactElement {
  const state = useThemeState();
  const named = useNamedThemes();
  const all = useMemo(() => [...BUILT_IN_THEMES, ...named, ...state.custom], [named, state.custom]);
  const [base, setBase] = useState(
    () => startTheme(state.choice, all, matchMedia("(prefers-color-scheme: dark)").matches).name,
  );
  const [draft, setDraft] = useState<Draft>(() =>
    draftFrom(all.find((each) => each.name === base) ?? LIGHT_THEME),
  );
  const [error, setError] = useState<string | null>(null);
  const picker = useRef<HTMLInputElement>(null);
  const baseId = useId();
  const nameId = useId();
  const theme = useMemo(() => draftTheme(draft), [draft]);
  const warnings = contrastWarnings(draft.colors);
  const saved = state.custom.find((each) => each.label === theme.label);

  useEffect(() => themeStore.previewTheme(theme), [theme]);
  useEffect(() => () => themeStore.endPreview(), []);

  function startFrom(name: string): void {
    const picked = all.find((each) => each.name === name);

    if (picked) {
      setBase(name);
      setDraft({
        label: state.custom.includes(picked) ? picked.label : `${picked.label} copy`,
        colors: picked.colors,
      });
    }
  }

  async function importFile(file: File | undefined): Promise<void> {
    setError(null);

    if (!file) {
      return;
    }

    if (file.size > MAX_THEME_FILE_BYTES) {
      setError(`${file.name} is too large to be a theme.`);
      return;
    }

    const result = parseThemeFile(await file.text().catch(() => ""));

    if (result.kind === "invalid") {
      setError(result.message);
      return;
    }

    setDraft(draftFrom(result.theme));
  }

  function remove(name: string): void {
    if (!themeStore.removeCustom(name)) {
      setError(SAVE_ERROR["not-saved"]);
      return;
    }

    props.onClose();
  }

  function save(): void {
    const result = themeStore.addCustom(theme);

    if (result.kind !== "saved") {
      setError(SAVE_ERROR[result.kind]);
      return;
    }

    themeStore.choose({ kind: "named", name: result.theme.name });
    props.onClose();
  }

  return (
    <ModalDialog title="Design a theme" wide onClose={props.onClose}>
      <div className="form-field">
        <label htmlFor={baseId}>Start from</label>
        <select
          id={baseId}
          className="theme-editor-base"
          value={base}
          onChange={(event) => startFrom(event.target.value)}
        >
          {all.map((each) => (
            <option key={each.name} value={each.name}>
              {each.label}
            </option>
          ))}
        </select>
      </div>
      <ThemeEditorFields
        colors={draft.colors}
        onChange={(role, value) => setDraft(setRole(draft, role, value))}
      />
      {warnings.length > 0 && (
        <ul className="theme-editor-warnings" aria-label="Contrast warnings">
          {warnings.map((line) => (
            <li key={line}>{line}</li>
          ))}
        </ul>
      )}
      <div className="form-field">
        <label htmlFor={nameId}>Name</label>
        <input
          id={nameId}
          maxLength={MAX_LABEL}
          value={draft.label}
          onChange={(event) => setDraft({ ...draft, label: event.target.value })}
        />
      </div>
      <div className="theme-editor-tools">
        <button type="button" className="button small" onClick={() => picker.current?.click()}>
          Import a file
        </button>
        <button
          type="button"
          className="button small"
          disabled={draftName(draft) === ""}
          onClick={() => downloadText(exportFileName(theme), exportThemeFile(theme))}
        >
          Export
        </button>
        <input
          ref={picker}
          type="file"
          accept=".json,application/json"
          className="visually-hidden"
          tabIndex={-1}
          aria-hidden="true"
          onChange={(event) => void importFile(event.target.files?.[0])}
        />
      </div>
      {error && <p className="form-error">{error}</p>}
      <div className="modal-actions">
        {saved && (
          <button type="button" className="button" onClick={() => remove(saved.name)}>
            Delete
          </button>
        )}
        <button type="button" className="button" onClick={props.onClose}>
          Cancel
        </button>
        <button
          type="button"
          className="button primary"
          disabled={draftName(draft) === ""}
          onClick={save}
        >
          Save and use
        </button>
      </div>
    </ModalDialog>
  );
}
