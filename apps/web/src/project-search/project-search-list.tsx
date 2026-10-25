import { useEffect, type MouseEvent, type ReactElement } from "react";

import type { ProjectSearchResults } from "../contract/project-search-contract.ts";
import type { FlatHit } from "./project-search-model.ts";
import { ProjectSearchLine } from "./project-search-line.tsx";
import type { ParsedQuery } from "./project-search-query.ts";

export type ProjectSearchListProps = {
  listId: string;
  results: ProjectSearchResults;
  /* what found these results, for the marks */
  query: ParsedQuery;
  active: number;
  stale: boolean;
  optionId(index: number): string;
  onActive(index: number): void;
  onPick(index: number, event: MouseEvent): void;
  onInsert(index: number): void;
};

function Row(props: {
  hit: FlatHit;
  id: string;
  selected: boolean;
  query: ParsedQuery;
  onActive(): void;
  onPick(event: MouseEvent): void;
  onInsert(): void;
}): ReactElement {
  return (
    <div
      id={props.id}
      role="option"
      aria-selected={props.selected}
      className="palette-row project-search-row"
      onMouseDown={(event) => event.preventDefault()}
      onMouseMove={props.onActive}
      onClick={props.onPick}
    >
      <span className="project-search-line tabular" aria-hidden="true">
        {props.hit.line}
      </span>
      <span className="project-search-text">
        <ProjectSearchLine text={props.hit.text} query={props.query} />
      </span>
      {props.selected && (
        <button
          type="button"
          className="project-search-insert"
          tabIndex={-1}
          aria-label={`Insert ${props.hit.path}:${props.hit.line} into the message`}
          onClick={(event) => {
            event.stopPropagation();
            props.onInsert();
          }}
        >
          Insert
        </button>
      )}
    </div>
  );
}

export function ProjectSearchList(props: ProjectSearchListProps): ReactElement {
  const activeId = props.active >= 0 ? props.optionId(props.active) : null;
  const starts = props.results.files.map((_, at) =>
    props.results.files.slice(0, at).reduce((sum, each) => sum + each.hits.length, 0),
  );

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
        const titleId = `${props.listId}-${file.path}`;

        return (
          <div key={file.path} role="group" aria-labelledby={titleId}>
            <div className="palette-section project-search-file" id={titleId} role="presentation">
              {file.path}
            </div>
            {file.hits.map((hit, hitAt) => {
              const at = (starts[fileAt] ?? 0) + hitAt;

              return (
                <Row
                  key={hit.line}
                  hit={{ key: `${file.path}:${hit.line}`, path: file.path, ...hit }}
                  id={props.optionId(at)}
                  selected={at === props.active}
                  query={props.query}
                  onActive={() => props.onActive(at)}
                  onPick={(event) => props.onPick(at, event)}
                  onInsert={() => props.onInsert(at)}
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
