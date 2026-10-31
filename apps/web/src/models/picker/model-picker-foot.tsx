import type { ReactElement } from "react";

import type { SegmentOption } from "../../ui/segmented.tsx";
import { Segmented } from "../../ui/segmented.tsx";
import { CheckGlyph } from "./model-picker-icons.tsx";

export type FootAction = {
  id: string;
  label: string;
  hint?: string;
  /* set: an on or off row, with a check on the left */
  checked?: boolean;
  run(): void;
};

/* picking a level keeps the popover open */
export function ModelPickerEffort(props: {
  options: readonly SegmentOption<string>[];
  value: string;
  onChange(value: string): void;
}): ReactElement {
  return (
    <div className="model-pop-effort">
      <div className="model-pop-label">Effort</div>
      <Segmented
        label="Effort"
        options={props.options}
        value={props.value}
        onChange={props.onChange}
        stretch
      />
    </div>
  );
}

export function ModelPickerFoot(props: {
  actions: readonly FootAction[];
  onRun(action: FootAction): void;
}): ReactElement | null {
  if (props.actions.length === 0) {
    return null;
  }

  return (
    <div className="model-pop-foot">
      {props.actions.map((action) => (
        <button
          key={action.id}
          type="button"
          className="model-pop-action"
          aria-pressed={action.checked}
          onClick={() => props.onRun(action)}
        >
          <span className="model-pop-check" aria-hidden="true">
            {action.checked === true && <CheckGlyph />}
          </span>
          <span className="model-pop-name">{action.label}</span>
          {action.hint && <span className="model-pop-hint">{action.hint}</span>}
        </button>
      ))}
    </div>
  );
}
