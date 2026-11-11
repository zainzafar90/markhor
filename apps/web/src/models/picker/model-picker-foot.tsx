import type { ReactElement } from "react";

import { Icon, MoveIcon } from "../../art/icon.tsx";

const FOOT_ICONS: Record<string, ReactElement> = {
  fresh: (
    <Icon size={16}>
      <path d="M4 12a8 8 0 1 0 3-6.2M4 4v5h5" />
    </Icon>
  ),
  "switch-agent": <MoveIcon size={16} />,
  fast_mode: (
    <Icon size={16}>
      <path d="M13 3L5 14h6l-1 7 8-11h-6z" />
    </Icon>
  ),
  thinking: (
    <Icon size={16}>
      <path d="M9 18h6M10 21h4M12 3a6 6 0 0 0-4 10.5c.6.6 1 1.4 1 2.5h6c0-1.1.4-1.9 1-2.5A6 6 0 0 0 12 3z" />
    </Icon>
  ),
  compare: (
    <Icon size={16}>
      <path d="M7 4v16M17 4v16M3 8h8M13 16h8" />
    </Icon>
  ),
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
