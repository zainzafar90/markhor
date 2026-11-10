import { useEffect, useId, useRef, useState, type FormEvent, type ReactElement } from "react";

import { ModalDialog } from "../../shell/modal-dialog.tsx";
import { themeStore } from "../theme-store.ts";
import { themeSlug } from "../theme-vscode-fallback.ts";
import { installExtension, type FoundTheme } from "./openvsx-install.ts";
import { isAbort, messageOf } from "./openvsx-error.ts";
import { ExtensionList, FoundList } from "./openvsx-lists.tsx";
import { searchThemes, type OpenVsxExtension } from "./openvsx-search.ts";

type Busy = "search" | "get" | null;

const SAVE_ERROR = {
  full: "You have the most custom themes this device keeps. Delete one first.",
  "not-saved": "This device would not save the theme.",
} as const;

export function OpenVsxDialog(props: { onClose(): void }): ReactElement {
  const searchId = useId();
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<OpenVsxExtension[] | null>(null);
  const [found, setFound] = useState<FoundTheme[] | null>(null);
  const [picked, setPicked] = useState<number | null>(null);
  const [busy, setBusy] = useState<Busy>(null);
  const [error, setError] = useState<string | null>(null);
  const request = useRef<AbortController | null>(null);
  const chosen = picked === null ? null : found?.[picked]?.result;
  const theme = chosen?.kind === "ok" ? chosen.theme : null;

  useEffect(
    () => () => {
      request.current?.abort();
      themeStore.endPreview();
    },
    [],
  );

  async function run<T>(
    kind: Exclude<Busy, null>,
    work: (signal: AbortSignal) => Promise<T>,
  ): Promise<T | null> {
    request.current?.abort();

    const controller = new AbortController();

    request.current = controller;
    setBusy(kind);
    setError(null);

    try {
      return await work(controller.signal);
    } catch (reason) {
      if (!isAbort(reason)) {
        setError(messageOf(reason));
      }

      return null;
    } finally {
      if (request.current === controller) {
        setBusy(null);
      }
    }
  }

  async function search(event: FormEvent): Promise<void> {
    event.preventDefault();

    const list = await run("search", (signal) => searchThemes(query, signal));

    if (list) {
      setResults(list);
      setFound(null);
    }
  }

  async function get(extension: OpenVsxExtension): Promise<void> {
    const themes = await run("get", (signal) =>
      installExtension(extension, themeStore.themes(), signal),
    );

    if (themes) {
      setFound(themes);
      setPicked(null);
      themeStore.endPreview();
    }
  }

  function pick(index: number): void {
    const result = found?.[index]?.result;

    setPicked(index);

    if (result?.kind === "ok") {
      themeStore.previewTheme(result.theme);
    }
  }

  function save(): void {
    const label = picked === null ? "" : (found?.[picked]?.label ?? "");

    if (!theme || label === "") {
      return;
    }

    const saved = themeStore.addCustom({ ...theme, label, name: themeSlug(label) });

    if (saved.kind !== "saved") {
      setError(SAVE_ERROR[saved.kind]);
      return;
    }

    themeStore.choose({ kind: "named", name: saved.theme.name });
    props.onClose();
  }

  return (
    <ModalDialog title="Find a theme online" onClose={props.onClose}>
      <form className="form-field" onSubmit={(event) => void search(event)}>
        <label htmlFor={searchId}>Search Open VSX</label>
        <input
          id={searchId}
          type="search"
          maxLength={80}
          autoComplete="off"
          spellCheck={false}
          placeholder="Theme name, then press Enter"
          value={query}
          onChange={(event) => setQuery(event.target.value)}
        />
      </form>
      <p className="form-hint" aria-live="polite">
        {busy === "search" && "Searching open-vsx.org…"}
        {busy === "get" && "Downloading the theme…"}
      </p>
      {found ? (
        <FoundList found={found} picked={picked} onPick={pick} />
      ) : (
        results && (
          <ExtensionList
            extensions={results}
            disabled={busy !== null}
            onGet={(each) => void get(each)}
          />
        )
      )}
      {error && <p className="form-error">{error}</p>}
      <div className="modal-actions">
        {found && (
          <button
            type="button"
            className="button"
            onClick={() => {
              setFound(null);
              themeStore.endPreview();
            }}
          >
            Back to results
          </button>
        )}
        <button type="button" className="button" onClick={props.onClose}>
          Cancel
        </button>
        <button type="button" className="button primary" disabled={!theme} onClick={save}>
          Save and use
        </button>
      </div>
    </ModalDialog>
  );
}
