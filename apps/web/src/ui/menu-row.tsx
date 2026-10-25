import type { ReactElement } from "react";

/* a side control: a star, or a glyph action */
export type MenuToggle = { label: string; pressed: boolean; run(): void; glyph?: string };

export type MenuRowItem = {
  id: string;
  label: string;
  run(): void;
  hint?: string;
  danger?: boolean;
  disabled?: boolean;
  checked?: boolean;
  toggle?: MenuToggle;
};

export function MenuRow(props: {
  item: MenuRowItem;
  bindButton(node: HTMLButtonElement | null): void;
  bindToggle(node: HTMLButtonElement | null): void;
  onFocus(): void;
  onPick(): void;
}): ReactElement {
  const { item, bindButton, bindToggle } = props;
  const button = (
    <button
      ref={bindButton}
      onFocus={props.onFocus}
      type="button"
      role={item.checked === undefined ? "menuitem" : "menuitemradio"}
      aria-checked={item.checked}
      tabIndex={-1}
      className={item.danger ? "menu-item menu-item-danger" : "menu-item"}
      aria-disabled={item.disabled || undefined}
      onClick={props.onPick}
    >
      <span>{item.label}</span>
      {item.hint && <span className="menu-hint">{item.hint}</span>}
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
