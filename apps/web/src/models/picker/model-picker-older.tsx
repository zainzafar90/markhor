import { memo, type ReactElement } from "react";

import { CaretIcon } from "../../art/icon.tsx";
import type { OlderEntry, PickerEntry } from "./model-picker-sections.ts";

export const ModelPickerOlder = memo(function ModelPickerOlder(props: {
  entry: OlderEntry;
  id: string;
  active: boolean;
  onPick(entry: PickerEntry, shift: boolean): void;
  onHover(key: string): void;
}): ReactElement {
  const { entry } = props;

  return (
    <>
      <div className="model-pop-divider" role="presentation" />
      <div
        id={props.id}
        role="option"
        className="model-pop-row model-pop-older"
        aria-selected={props.active}
        aria-label={`Older models, ${entry.count}, ${entry.open ? "shown" : "hidden"}`}
        data-active={props.active || undefined}
        data-open={entry.open || undefined}
        onMouseMove={() => props.onHover(entry.key)}
        onClick={(event) => props.onPick(entry, event.shiftKey)}
      >
        <span className="model-pop-name">Older models</span>
        <span className="model-pop-hint">{entry.count}</span>
        <span className="model-pop-chevron" aria-hidden="true">
          <CaretIcon size={14} />
        </span>
      </div>
    </>
  );
});
