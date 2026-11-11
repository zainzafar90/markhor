import { memo, type ReactElement } from "react";

import "../../styles/model-picker-rows.css";
import { CheckIcon } from "../../art/icon.tsx";
import { StarGlyph } from "./model-picker-icons.tsx";
import {
  pickerEntryDisabled,
  type OlderEntry,
  type PickerEntry,
  type PickerRow,
} from "./model-picker-sections.ts";

function StarButton(props: { star: NonNullable<PickerRow["star"]> }): ReactElement {
  const { star } = props;

  return (
    <button
      type="button"
      tabIndex={-1}
      className="model-pop-star"
      aria-pressed={star.pressed}
      aria-label={star.label}
      title={star.label}
      onClick={(event) => {
        event.stopPropagation();
        star.run();
      }}
    >
      <StarGlyph filled={star.pressed} />
    </button>
  );
}

function UseBody(props: { id: string; problem: string | null }): ReactElement {
  return (
    <>
      <span className="model-pop-name">Use “{props.id}”</span>
      {props.problem !== null && <span className="model-pop-hint">{props.problem}</span>}
    </>
  );
}

function RowBody(props: { row: PickerRow }): ReactElement {
  const { row } = props;

  return (
    <>
      <span className="model-pop-name">{row.label}</span>
      {row.hint !== null && <span className="model-pop-hint">{row.hint}</span>}
      {row.star === null ? (
        <span className="model-pop-star-slot" />
      ) : (
        <StarButton star={row.star} />
      )}
      <span className="model-pop-check" aria-hidden="true">
        {row.current && <CheckIcon size={14} />}
      </span>
    </>
  );
}

/* memo: arrowing re-renders two rows, not five hundred */
export const ModelPickerRow = memo(function ModelPickerRow(props: {
  entry: Exclude<PickerEntry, OlderEntry>;
  id: string;
  active: boolean;
  onPick(entry: PickerEntry, shift: boolean): void;
  onHover(key: string): void;
}): ReactElement {
  const { entry } = props;
  const disabled = pickerEntryDisabled(entry);

  return (
    <div
      id={props.id}
      role="option"
      className="model-pop-row"
      data-use={entry.kind === "use" || undefined}
      aria-selected={props.active}
      aria-current={entry.kind === "row" && entry.row.current ? "true" : undefined}
      aria-disabled={disabled || undefined}
      data-active={props.active || undefined}
      onMouseMove={() => props.onHover(entry.key)}
      onClick={(event) => props.onPick(entry, event.shiftKey)}
    >
      {entry.kind === "use" ? (
        <UseBody id={entry.use.id} problem={entry.use.problem} />
      ) : (
        <RowBody row={entry.row} />
      )}
    </div>
  );
});
