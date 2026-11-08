import { useEffect, useId, useState, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { BackIcon, FolderIcon } from "../art/icon.tsx";
import {
  absolutePath,
  childPath,
  crumbs,
  homeOf,
  mayEnterMatch,
  listingOf,
  mergedEntries,
  readTypedPath,
} from "./browse-paging.ts";
import { useFolderBrowser } from "./use-folder-browser.ts";

const FILTER_DEBOUNCE_MS = 200;

function useDebounced(value: string): string {
  const [settled, setSettled] = useState(value);

  useEffect(() => {
    const timer = window.setTimeout(() => setSettled(value.trim()), FILTER_DEBOUNCE_MS);

    return () => window.clearTimeout(timer);
  }, [value]);

  return settled;
}

/* home-limited; the server refuses anything outside */
export function FolderBrowser(props: {
  session: AppSession;
  chooseLabel: string;
  start?: string;
  onChoose(path: string): void;
}): ReactElement {
  const filterId = useId();
  const [shown, setShown] = useState(props.start ?? "");
  const [filter, setFilter] = useState("");
  const [knownHome, setKnownHome] = useState<string | null>(null);
  const settled = useDebounced(filter);
  const typed = settled === "" ? null : readTypedPath(settled, knownHome, shown);
  const path = typed?.kind === "at" ? typed.path : shown;
  const q = typed?.kind === "at" ? typed.q : "";
  const query = useFolderBrowser(props.session, path, q);
  const pages = query.data?.pages ?? [];
  const entries = mergedEntries(pages);
  const home = homeOf(pages);

  if (home !== null && home !== knownHome) {
    setKnownHome(home);
  }

  const trail = crumbs(path);
  const parent = trail.at(-2);

  function enter(next: string): void {
    setShown(next);
    setFilter("");
  }

  function enterOnlyMatch(): void {
    if (!mayEnterMatch(filter, settled, typed, listingOf(query)) || query.isFetching) {
      return;
    }

    const folders = entries.filter((entry) => entry.is_dir);

    if (folders.length === 1 && folders[0] !== undefined) {
      enter(childPath(path, folders[0].name));
    }
  }

  return (
    <div className="folder-browser">
      <div className="folder-head">
        <button
          type="button"
          className="icon-button small"
          aria-label="Up one folder"
          title="Up one folder"
          disabled={parent === undefined}
          onClick={() => parent && enter(parent.path)}
        >
          <BackIcon size={14} />
        </button>
        <nav className="folder-crumbs" aria-label="Folder path">
          {trail.map((crumb) => (
            <button
              key={crumb.path}
              type="button"
              className="folder-crumb"
              onClick={() => enter(crumb.path)}
              aria-current={crumb.path === path ? "location" : undefined}
            >
              {crumb.label}
            </button>
          ))}
        </nav>
      </div>
      <label htmlFor={filterId} className="visually-hidden">
        Type a path or filter this folder
      </label>
      <input
        id={filterId}
        className="folder-filter"
        type="search"
        placeholder="Filter, or type a path like ~/code"
        autoComplete="off"
        spellCheck={false}
        value={filter}
        onChange={(event) => setFilter(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === "Enter") {
            enterOnlyMatch();
          }
        }}
      />
      {typed?.kind === "outside" && (
        <p className="form-error" role="alert">
          That path is outside your home folder.
        </p>
      )}
      <ul className="folder-list" aria-label="Folders" aria-busy={query.isFetching}>
        {query.isPending && <li className="folder-note">Reading folder…</li>}
        {query.isError && (
          <li className="folder-note form-error" role="alert">
            {query.error.message}
          </li>
        )}
        {query.isSuccess && entries.length === 0 && (
          <li className="folder-note">
            {q === "" ? "This folder is empty." : `Nothing matches “${q}”.`}
          </li>
        )}
        {entries.map((entry) =>
          entry.is_dir ? (
            <li key={entry.name}>
              <button
                type="button"
                className="folder-entry"
                onClick={() => enter(childPath(path, entry.name))}
              >
                <FolderIcon size={15} />
                <span className="folder-name">{entry.name}</span>
                {entry.is_git_repo && <span className="git-badge">git</span>}
              </button>
            </li>
          ) : (
            <li key={entry.name} className="folder-entry folder-file">
              <span className="folder-name">{entry.name}</span>
            </li>
          ),
        )}
        {query.hasNextPage && (
          <li>
            <button
              type="button"
              className="sidebar-more"
              disabled={query.isFetchingNextPage}
              onClick={() => void query.fetchNextPage()}
            >
              {query.isFetchingNextPage ? "Loading…" : "Load more"}
            </button>
          </li>
        )}
      </ul>
      <div className="folder-choice">
        <span className="panel-path">{home ? absolutePath(home, path) : "…"}</span>
        <button
          type="button"
          className="button primary"
          disabled={home === null}
          onClick={() => home && props.onChoose(absolutePath(home, path))}
        >
          {props.chooseLabel}
        </button>
      </div>
    </div>
  );
}
