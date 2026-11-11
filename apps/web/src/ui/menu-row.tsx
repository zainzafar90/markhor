import type { ReactElement, ReactNode } from "react";

import { CheckIcon } from "../art/icon.tsx";

type MenuToggle = { label: string; pressed: boolean; run(): void; glyph?: ReactNode };

export type MenuRowItem = {
  id: string;
  label: string;
  run(): void;
  icon?: ReactNode;
  hint?: string;
  danger?: boolean;
  /* hairline above: choices end, actions begin */
  divided?: boolean;
  disabled?: boolean;
  checked?: boolean;
  /* with checked: on/off row, not a radio */
  checkbox?: boolean;
  /* runs instead of run on a shift-click */
  shiftRun?(): void;
  toggle?: MenuToggle;
};

function rowRole(item: MenuRowItem): "menuitem" | "menuitemradio" | "menuitemcheckbox" {
  if (item.checked === undefined) {
    return "menuitem";
  }

  return item.checkbox ? "menuitemcheckbox" : "menuitemradio";
}

export function pickedAction(item: MenuRowItem, shift: boolean): () => void {
  return shift && item.shiftRun ? item.shiftRun : item.run;
}

export function MenuRow(props: {
  item: MenuRowItem;
  bindButton(node: HTMLButtonElement | null): void;
  bindToggle(node: HTMLButtonElement | null): void;
  onFocus(): void;
  onPick(shift: boolean): void;
}): ReactElement {
  const { item, bindButton, bindToggle } = props;
  const button = (
    <button
      ref={bindButton}
      onFocus={props.onFocus}
      type="button"
      role={rowRole(item)}
      aria-checked={item.checked}
      tabIndex={-1}
      className={item.danger ? "menu-item menu-item-danger" : "menu-item"}
      aria-disabled={item.disabled || undefined}
      data-divided={item.divided || undefined}
      onPointerMove={(event) => {
        /* hover and focus share one highlighted row */
        if (!item.disabled && document.activeElement !== event.currentTarget) {
          event.currentTarget.focus({ preventScroll: true });
        }
      }}
      onClick={(event) => props.onPick(event.shiftKey)}
    >
      <span className="menu-item-label">
        {item.icon}
        <span>{item.label}</span>
      </span>
      {item.hint && <span className="menu-hint">{item.hint}</span>}
      {item.checked === true && <CheckIcon size={13} />}
    </button>
  );

  if (!item.toggle) {
    return button;
  }

  const { toggle } = item;

  return (
    <div role="none" className="menu-row">
      {button}
      <button
        ref={bindToggle}
        type="button"
        role={toggle.glyph === undefined ? "menuitemcheckbox" : "menuitem"}
        aria-checked={toggle.glyph === undefined ? toggle.pressed : undefined}
        aria-label={toggle.label}
        title={toggle.label}
        tabIndex={-1}
        className="menu-toggle"
        onClick={toggle.run}
      >
        {toggle.glyph ?? (toggle.pressed ? "★" : "☆")}
      </button>
    </div>
  );
}
