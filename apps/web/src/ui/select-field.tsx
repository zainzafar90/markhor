import { useRef, useState, type KeyboardEvent, type ReactElement } from "react";

import { CaretIcon } from "../art/icon.tsx";
import "../styles/select-field.css";
import { Menu } from "./menu.tsx";
import { choiceItems, shownLabel, type SelectChoice } from "./select-choices.ts";

export type { SelectChoice };

/* replaces the native select; the menu is a top-layer popover */
export function SelectField<T extends string>(props: {
  label: string;
  id?: string;
  choices: readonly SelectChoice<T>[];
  value: T;
  onChange(value: T): void;
  compact?: boolean;
  disabled?: boolean;
  invalid?: boolean;
  describedBy?: string;
}): ReactElement {
  const trigger = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  const shown = shownLabel(props.choices, props.value);
  const icon = props.choices.find((choice) => choice.value === props.value)?.icon;
  const items = choiceItems(props.choices, props.value, props.onChange).map((item) => ({
    ...item,
    run: () => {
      item.run();
      trigger.current?.focus();
    },
  }));

  function onKeyDown(event: KeyboardEvent<HTMLButtonElement>): void {
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      setOpen(true);
    }
  }

  return (
    <>
      <button
        ref={trigger}
        id={props.id}
        type="button"
        className={props.compact ? "select-field select-field-compact" : "select-field"}
        disabled={props.disabled}
        aria-haspopup="menu"
        aria-expanded={open}
        aria-invalid={props.invalid || undefined}
        aria-describedby={props.describedBy}
        aria-label={`${props.label}: ${shown}`}
        title={shown}
        onClick={() => setOpen(true)}
        onKeyDown={onKeyDown}
      >
        {icon}
        <span className="select-field-value">{shown}</span>
        <CaretIcon size={11} />
      </button>
      {open && (
        <Menu
          label={props.label}
          items={items}
          anchor={trigger}
          align="start"
          matchAnchor={!props.compact}
          onClose={(refocus) => {
            setOpen(false);

            if (refocus) {
              trigger.current?.focus();
            }
          }}
        />
      )}
    </>
  );
}
