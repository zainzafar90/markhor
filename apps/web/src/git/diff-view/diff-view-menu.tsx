import { useRef, useState, type ReactElement } from "react";

import { CaretIcon } from "../../art/icon.tsx";
import { Menu, type MenuItem } from "../../ui/menu.tsx";
import type { FlagStore } from "../../markdown/rich/rich-flag-store.ts";
import {
  diffAltColorsFlag,
  diffHideTestsFlag,
  diffIgnoreSpaceFlag,
  diffSplitFlag,
  diffWrapFlag,
  useDiffViewPrefs,
} from "./diff-view-prefs.ts";

function row(id: string, label: string, on: boolean, flag: FlagStore): MenuItem {
  return { id, label, checked: on, checkbox: true, run: () => flag.set(!on) };
}

/* the five per-device diff view options */
export function DiffViewMenu(props: { hasTests: boolean }): ReactElement {
  const prefs = useDiffViewPrefs();
  const [open, setOpen] = useState(false);
  const anchor = useRef<HTMLButtonElement>(null);
  const items = [
    row("split", "Split", prefs.split, diffSplitFlag),
    row("wrap", "Wrap", prefs.wrap, diffWrapFlag),
    row("space", "Ignore whitespace", prefs.ignoreSpace, diffIgnoreSpaceFlag),
    row("alt", "Blue and orange", prefs.altColors, diffAltColorsFlag),
    ...(props.hasTests || prefs.hideTests
      ? [row("tests", "Hide tests", prefs.hideTests, diffHideTestsFlag)]
      : []),
  ];

  return (
    <>
      <button
        ref={anchor}
        type="button"
        className="button small quiet diff-view-trigger"
        aria-haspopup="menu"
        aria-expanded={open}
        onClick={() => setOpen(!open)}
      >
        View
        <CaretIcon size={10} />
      </button>
      {open && (
        <Menu
          label="Diff view"
          items={items}
          anchor={anchor}
          onClose={(refocus) => {
            setOpen(false);

            if (refocus) {
              anchor.current?.focus();
            }
          }}
        />
      )}
    </>
  );
}
