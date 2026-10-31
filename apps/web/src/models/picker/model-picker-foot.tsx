import type { ReactElement } from "react";

import { CheckIcon } from "../../art/icon.tsx";

export type FootAction = {
  id: string;
  label: string;
  hint?: string;
  /* set: an on or off row, with a check on the left */
  checked?: boolean;
  run(): void;
};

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
          <span className="model-pop-name">{action.label}</span>
          {action.hint && <span className="model-pop-hint">{action.hint}</span>}
          <span className="model-pop-check" aria-hidden="true">
            {action.checked === true && <CheckIcon size={14} />}
          </span>
        </button>
      ))}
    </div>
  );
}
