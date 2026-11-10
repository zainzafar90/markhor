import {
  useEffect,
  useId,
  useMemo,
  useRef,
  useState,
  type ChangeEvent,
  type ReactElement,
} from "react";

import { ModalDialog } from "../shell/modal-dialog.tsx";
import { ThemeSwatch } from "./theme-list.tsx";
import { themeStore } from "./theme-store.ts";
import { themeSlug } from "./theme-vscode-fallback.ts";
import { importTheme } from "./theme-import.ts";
import { MAX_THEME_BYTES, type ImportResult } from "./theme-vscode.ts";

type Source = { text: string; fileName: string | null };

const SAVE_ERROR = {
  full: "You have the most custom themes this device keeps. Delete one first.",
  "not-saved": "This device would not save the theme.",
} as const;

function ImportSummary(props: { result: Extract<ImportResult, { kind: "ok" }> }): ReactElement {
  const { result } = props;

  return (
    <div className="theme-import-summary" aria-live="polite">
      <p className="modal-text">
        <ThemeSwatch theme={result.theme} /> {result.mapped} colours mapped
        {result.fallback === result.theme ? "" : `; the rest come from ${result.fallback.label}`}.
        Previewing now.
      </p>
      {result.warnings.length > 0 && (
        <ul className="theme-import-warnings" aria-label="Warnings">
          {result.warnings.map((warning) => (
            <li key={warning}>{warning}</li>
          ))}
        </ul>
      )}
    </div>
  );
}

/* reads only the file the user picks */
export function ThemeImportDialog(props: { onClose(): void }): ReactElement {
  const [source, setSource] = useState<Source>({ text: "", fileName: null });
  const [label, setLabel] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const picker = useRef<HTMLInputElement>(null);
  const pasteId = useId();
  const nameId = useId();
  const result = useMemo(
    () =>
      source.text.trim() === ""
        ? null
        : importTheme(source.text, source.fileName, themeStore.themes()),
    [source],
  );
  const imported = result?.kind === "ok" ? result : null;
  const name = (label ?? imported?.theme.label ?? "").trim();

  useEffect(() => {
    if (imported) {
      themeStore.previewTheme(imported.theme);
    } else {
      themeStore.endPreview();
    }
  }, [imported]);

  useEffect(() => () => themeStore.endPreview(), []);

  async function pick(event: ChangeEvent<HTMLInputElement>): Promise<void> {
    const file = event.target.files?.[0];

    setError(null);

    if (!file) {
      return;
    }

    if (file.size > MAX_THEME_BYTES) {
      setError(`${file.name} is over 1 MB.`);
      return;
    }

    try {
      setSource({ text: await file.text(), fileName: file.name });
      setLabel(null);
    } catch (reason) {
      console.warn("theme: could not read the picked file", reason);
      setError(`Could not read ${file.name}.`);
    }
  }

  function save(): void {
    if (!imported || name === "") {
      return;
    }

    const theme = { ...imported.theme, label: name.slice(0, 60), name: themeSlug(name) };
    const saved = themeStore.addCustom(theme);

    if (saved.kind !== "saved") {
      setError(SAVE_ERROR[saved.kind]);
      return;
    }

    themeStore.choose({ kind: "named", name: saved.theme.name });
    props.onClose();
  }

  return (
    <ModalDialog title="Import a theme" wide onClose={props.onClose}>
      <div className="form-field">
        <label htmlFor={pasteId}>Theme JSON (Markhor or VS Code)</label>
        <textarea
          id={pasteId}
          className="theme-import-paste"
          rows={6}
          spellCheck={false}
          placeholder='{ "type": "dark", "colors": { "editor.background": "#1e1e2e" } }'
          value={source.text}
          onChange={(event) => setSource({ text: event.target.value, fileName: null })}
        />
      </div>
      <div className="theme-import-file">
        <button type="button" className="button small" onClick={() => picker.current?.click()}>
          Choose a .json file
        </button>
        {source.fileName !== null && <span className="form-hint">{source.fileName}</span>}
        <input
          ref={picker}
          type="file"
          accept=".json,.jsonc,application/json"
          className="visually-hidden"
          tabIndex={-1}
          aria-hidden="true"
          onChange={(event) => void pick(event)}
        />
      </div>
      {result?.kind === "invalid" && <p className="form-error">{result.message}</p>}
      {imported && <ImportSummary result={imported} />}
      {imported && (
        <div className="form-field">
          <label htmlFor={nameId}>Name</label>
          <input
            id={nameId}
            maxLength={60}
            value={label ?? imported.theme.label}
            onChange={(event) => setLabel(event.target.value)}
          />
        </div>
      )}
      {error && <p className="form-error">{error}</p>}
      <div className="modal-actions">
        <button type="button" className="button" onClick={props.onClose}>
          Cancel
        </button>
        <button
          type="button"
          className="button primary"
          disabled={!imported || name === ""}
          onClick={save}
        >
          Save and use
        </button>
      </div>
    </ModalDialog>
  );
}
