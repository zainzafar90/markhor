import type { ReactElement } from "react";

import { Icon, MoveIcon } from "../../art/icon.tsx";

const FOOT_ICONS: Record<string, ReactElement> = {
  fresh: (
    <Icon size={16}>
      <path d="M4 12a8 8 0 1 0 3-6.2M4 4v5h5" />
    </Icon>
  ),
  "switch-agent": <MoveIcon size={16} />,
};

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
          {FOOT_ICONS[action.id]}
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
