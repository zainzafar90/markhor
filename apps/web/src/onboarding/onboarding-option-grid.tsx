import { useRef, type KeyboardEvent, type ReactElement, type ReactNode } from "react";

import { StatusRing } from "../status/status-ring.tsx";
import { optionMove, tabStop } from "./onboarding-option-keys.ts";

export type GridOption = {
  key: string;
  label: string;
  sub: string;
  graphic: ReactNode;
};

/* one choice among a few; arrows move and choose, Enter keeps it */
export function OptionGrid(props: {
  label: string;
  options: readonly GridOption[];
  chosen: number;
  columns: number;
  onPick(index: number): void;
}): ReactElement {
  const { options, chosen } = props;
  const buttons = useRef<(HTMLButtonElement | null)[]>([]);

  function onKeyDown(event: KeyboardEvent<HTMLButtonElement>, index: number): void {
    const next = optionMove(event.key, index, options.length);

    if (next === null) {
      return;
    }

    event.preventDefault();
    buttons.current[next]?.focus();
    props.onPick(next);
  }

  return (
    <div
      className="onboarding-options"
      role="radiogroup"
      aria-label={props.label}
      style={{ gridTemplateColumns: `repeat(${props.columns}, minmax(0, 1fr))` }}
    >
      {options.map((option, index) => {
        const on = index === chosen;

        return (
          <button
            key={option.key}
            ref={(node) => {
              buttons.current[index] = node;
            }}
            type="button"
            role="radio"
            className="onboarding-option"
            aria-checked={on}
            data-chosen={on}
            tabIndex={tabStop(chosen, index) ? 0 : -1}
            onClick={() => props.onPick(index)}
            onKeyDown={(event) => onKeyDown(event, index)}
          >
            {option.graphic}
            <span className="onboarding-option-row">
              <span className="onboarding-option-label">{option.label}</span>
              <span className="onboarding-option-sub">{option.sub}</span>
              {on && (
                <span className="onboarding-option-mark">
                  <StatusRing status="done" decorative />
                </span>
              )}
            </span>
          </button>
        );
      })}
    </div>
  );
}
