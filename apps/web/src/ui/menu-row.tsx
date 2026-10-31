import type { ReactElement, ReactNode } from "react";

import { CheckIcon } from "../art/icon.tsx";

/* a side control: a star, or a glyph action */
export type MenuToggle = { label: string; pressed: boolean; run(): void; glyph?: ReactNode };

export type MenuRowItem = {
  id: string;
  label: string;
  run(): void;
  icon?: ReactNode;
  hint?: string;
  danger?: boolean;
  disabled?: boolean;
  checked?: boolean;
  /* with checked: an on or off row, not a radio */
  checkbox?: boolean;
  /* runs instead of run on a shift-click */
  shiftRun?(): void;
  toggle?: MenuToggle;
};

export function rowRole(item: MenuRowItem): "menuitem" | "menuitemradio" | "menuitemcheckbox" {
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
