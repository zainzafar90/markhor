import type { ReactElement } from "react";

import { ModelPickerOlder } from "./model-picker-older.tsx";
import { ModelPickerRow } from "./model-picker-row.tsx";
import type { PickerEntry, PickerNote, PickerView } from "./model-picker-sections.ts";

const SKELETON_WIDTHS = ["58%", "44%", "66%", "50%"];

function Skeleton(): ReactElement {
  return (
    <div aria-hidden="true">
      {SKELETON_WIDTHS.map((width) => (
        <div key={width} className="model-pop-skeleton">
          <span style={{ width }} />
        </div>
      ))}
    </div>
  );
}

function Note(props: { note: PickerNote; onRetry(): void }): ReactElement {
  return (
    <div className="model-pop-note" role="status">
      <span>{props.note.text}</span>
      {props.note.retry && (
        <button type="button" className="model-pop-retry" onClick={props.onRetry}>
          Retry
        </button>
      )}
    </div>
  );
}

/* one listbox; focus stays in the search field */
export function ModelPickerList(props: {
  view: PickerView;
  listId: string;
  activeKey: string | null;
  loading: boolean;
  notes: readonly PickerNote[];
  onPick(entry: PickerEntry, shift: boolean): void;
  onHover(key: string): void;
  onRetry(): void;
}): ReactElement {
  const { view } = props;

  function rowFor(entry: PickerEntry): ReactElement {
    if (entry.kind === "older") {
      return (
        <ModelPickerOlder
          key={entry.key}
          entry={entry}
          id={`${props.listId}-${entry.key}`}
          active={entry.key === props.activeKey}
          onPick={props.onPick}
          onHover={props.onHover}
        />
      );
    }

    return (
      <ModelPickerRow
        key={entry.key}
        entry={entry}
        id={`${props.listId}-${entry.key}`}
        active={entry.key === props.activeKey}
        onPick={props.onPick}
        onHover={props.onHover}
      />
    );
  }

  const use = view.flat.find((entry) => entry.kind === "use");

  return (
    <div className="model-pop-list">
      <div id={props.listId} role="listbox" aria-label="Models" aria-busy={props.loading}>
        {view.sections.map((section) => (
          <div key={section.key} role="group" aria-label={section.label}>
            <div className="model-pop-label" aria-hidden="true">
              {section.label}
            </div>
            {section.entries.map((entry) => rowFor(entry))}
            {section.older && rowFor(section.older.toggle)}
            {section.older?.entries.map((entry) => rowFor(entry))}
          </div>
        ))}
        {use && rowFor(use)}
      </div>
      {props.loading && <Skeleton />}
      {!props.loading && view.flat.length === 0 && (
        <p className="model-pop-note">No matching models</p>
      )}
      {props.notes.map((note) => (
        <Note key={note.text} note={note} onRetry={props.onRetry} />
      ))}
    </div>
  );
}
