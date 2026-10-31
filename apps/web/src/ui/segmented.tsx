import { useRef, type KeyboardEvent, type ReactElement } from "react";

import { isRovingKey, rovingIndex } from "./roving-keys.ts";

export type SegmentOption<T extends string> = {
  value: T;
  label: string;
  disabled?: boolean;
};

/* radiogroup: one tab stop; arrows move and pick */
export function Segmented<T extends string>(props: {
  label: string;
  options: readonly SegmentOption<T>[];
  value: T;
  onChange(value: T): void;
  stretch?: boolean;
}): ReactElement {
  const buttons = useRef<(HTMLButtonElement | null)[]>([]);
  const { options } = props;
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

    if (!option) {
      return;
    }

    props.onChange(option.value);
    buttons.current[next]?.focus();
  }

  return (
    <div
      className={props.stretch ? "segmented segmented-stretch" : "segmented"}
      role="radiogroup"
      aria-label={props.label}
      onKeyDown={onKeyDown}
    >
      {options.map((option, index) => (
        <button
          key={option.value}
          ref={(node) => {
            buttons.current[index] = node;
          }}
          type="button"
          role="radio"
          className="segment"
          aria-checked={option.value === props.value}
          tabIndex={index === current ? 0 : -1}
          disabled={option.disabled}
          onClick={() => props.onChange(option.value)}
        >
          {option.label}
        </button>
      ))}
    </div>
  );
}
