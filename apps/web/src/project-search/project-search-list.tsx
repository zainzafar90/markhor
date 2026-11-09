import {
  memo,
  useCallback,
  useEffect,
  useMemo,
  useRef,
  type MouseEvent,
  type ReactElement,
} from "react";

import type { ProjectSearchResults } from "../contract/workspace/project-search-contract.ts";
import type { FileIndex, FileRef } from "../file-links/file-link-scan.ts";
import { ProjectSearchLine } from "./project-search-line.tsx";
import { parseInput, type ParsedQuery, type SearchInput } from "./project-search-queries.ts";

type ProjectSearchListProps = {
  listId: string;
  results: ProjectSearchResults;
  /* what found these results, for the marks */
  input: SearchInput;
  active: number;
  stale: boolean;
  /* null until the chat's file list has loaded */
  files: FileIndex | null;
  onLink(ref: FileRef): void;
  optionId(index: number): string;
  onActive(index: number): void;
  onPick(index: number, event: MouseEvent): void;
  onInsert(index: number): void;
};

type RowProps = {
  path: string;
  line: number;
  text: string;
  at: number;
  id: string;
  selected: boolean;
  query: ParsedQuery;
  files: FileIndex | null;
  onLink(ref: FileRef): void;
  onActive(at: number): void;
  onPick(at: number, event: MouseEvent): void;
  onInsert(at: number): void;
};

const Row = memo(function Row(props: RowProps): ReactElement {
  const { at } = props;

  return (
    <div
      id={props.id}
      role="option"
      aria-selected={props.selected}
      className="palette-row project-search-row"
      onMouseDown={(event) => event.preventDefault()}
      onMouseMove={() => props.onActive(at)}
      onClick={(event) => props.onPick(at, event)}
    >
      <span className="project-search-line tabular" aria-hidden="true">
        {props.line}
      </span>
      <span className="project-search-text">
        <ProjectSearchLine
          text={props.text}
          query={props.query}
          files={props.files}
          onLink={props.onLink}
        />
      </span>
      {props.selected && (
        <button
          type="button"
          className="project-search-insert"
          tabIndex={-1}
          aria-label={`Insert ${props.path}:${props.line} into the message`}
          onClick={(event) => {
            event.stopPropagation();
            props.onInsert(at);
          }}
        >
          Insert
        </button>
      )}
    </div>
  );
});

function fileStarts(results: ProjectSearchResults): number[] {
  let total = 0;

  return results.files.map((file) => {
    const start = total;

    total += file.hits.length;
    return start;
  });
}

export function ProjectSearchList(props: ProjectSearchListProps): ReactElement {
  const activeId = props.active >= 0 ? props.optionId(props.active) : null;
  const starts = useMemo(() => fileStarts(props.results), [props.results]);
  const query = useMemo(() => parseInput(props.input), [props.input]);
  const latest = useRef(props);

  /* stable row handlers call the newest ones */
  useEffect(() => {
    latest.current = props;
  });

  const onActive = useCallback((at: number) => latest.current.onActive(at), []);
  const onPick = useCallback(
    (at: number, event: MouseEvent) => latest.current.onPick(at, event),
    [],
  );
  const onInsert = useCallback((at: number) => latest.current.onInsert(at), []);
  const onLink = useCallback((ref: FileRef) => latest.current.onLink(ref), []);

  useEffect(() => {
    if (activeId) {
      document.getElementById(activeId)?.scrollIntoView({ block: "nearest" });
    }
  }, [activeId]);

  return (
    <div
      className="palette-list project-search-list"
      role="listbox"
      id={props.listId}
      aria-label="Matches"
      aria-busy={props.stale}
      data-stale={props.stale}
    >
      {props.results.files.map((file, fileAt) => {
        const titleId = `${props.listId}-${file.root_id ?? ""}-${file.path}`;

        return (
          <div key={`${file.root_id ?? ""}:${file.path}`} role="group" aria-labelledby={titleId}>
            <div className="palette-section project-search-file" id={titleId} role="presentation">
              {file.path}
            </div>
            {file.hits.map((hit, hitAt) => {
              const at = (starts[fileAt] ?? 0) + hitAt;

              return (
                <Row
                  key={hit.line}
                  path={file.path}
                  line={hit.line}
                  text={hit.text}
                  at={at}
                  id={props.optionId(at)}
                  selected={at === props.active}
                  query={query}
                  files={props.files}
                  onLink={onLink}
                  onActive={onActive}
                  onPick={onPick}
                  onInsert={onInsert}
                />
              );
            })}
            {file.more > 0 && (
              <div className="project-search-more" role="presentation">
                and {file.more}
                {file.more_capped ? "+" : ""} more in this file
              </div>
            )}
          </div>
        );
      })}
    </div>
  );
}
