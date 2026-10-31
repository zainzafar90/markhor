import { useRef, useState, type KeyboardEvent, type ReactElement } from "react";

import type { SegmentOption } from "../../ui/segmented.tsx";
import { isRovingKey, rovingIndex } from "../../ui/roving-keys.ts";
import { effortName } from "./model-picker-effort-names.ts";

/* rising bars; picking a level keeps the popover open */
export function ModelPickerEffort(props: {
  options: readonly SegmentOption<string>[];
  value: string;
  onChange(value: string): void;
}): ReactElement {
  const { options } = props;
  const buttons = useRef<(HTMLButtonElement | null)[]>([]);
  const [hover, setHover] = useState<string | null>(null);
  const current = Math.max(
    0,
    options.findIndex((option) => option.value === props.value),
  );

  function onKeyDown(event: KeyboardEvent<HTMLDivElement>): void {
    if (!isRovingKey(event.key)) {
      return;
    }

    event.preventDefault();
    const next = rovingIndex(
      event.key,
      current,
      options.map((option) => option.disabled === true),
    );
    const option = options[next];

    if (option) {
      props.onChange(option.value);
      buttons.current[next]?.focus();
    }
  }

  return (
    <div className="model-pop-effort">
      <span className="model-pop-effort-label">Effort</span>
      <div
        className="model-pop-meter"
        data-peak={current === options.length - 1 || undefined}
        role="radiogroup"
        aria-label="Effort"
        onKeyDown={onKeyDown}
        onMouseLeave={() => setHover(null)}
      >
        {options.map((option, index) => (
          <button
            key={option.value}
            ref={(node) => {
              buttons.current[index] = node;
            }}
            type="button"
            role="radio"
            className="model-pop-step"
            aria-checked={index === current}
            aria-label={effortName(option.value)}
            tabIndex={index === current ? 0 : -1}
            disabled={option.disabled}
            data-lit={index <= current || undefined}
            onMouseEnter={() => setHover(option.value)}
            onClick={() => props.onChange(option.value)}
          >
            <span style={{ height: `${28 + (72 * index) / Math.max(1, options.length - 1)}%` }} />
          </button>
        ))}
      </div>
      <span className="model-pop-effort-name">{effortName(hover ?? props.value)}</span>
    </div>
  );
}
