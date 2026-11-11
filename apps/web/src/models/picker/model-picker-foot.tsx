import type { ReactElement } from "react";

export type FootAction = {
  id: string;
  label: string;
  hint?: string;
  /* set: on or off row with check */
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
          {action.checked !== undefined && (
            <span
              className="model-pop-switch"
              data-on={action.checked || undefined}
              aria-hidden="true"
            />
          )}
        </button>
      ))}
    </div>
  );
}
