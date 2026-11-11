import { useRef, useState, type ReactElement } from "react";

import { CloseIcon } from "../../art/icon.tsx";
import { PlusGlyph } from "../../art/menu-icons.tsx";
import { Menu, type MenuItem } from "../../ui/menu.tsx";
import { Tooltip } from "../../ui/tooltip.tsx";
import { QuickChipIcon } from "./quick-chip-icon.tsx";
import { removeReply, togglePin } from "./quick-store.ts";

function replyItem(text: string, pinned: boolean): MenuItem {
  return {
    id: text,
    label: pinned ? `Unpin ${text}` : `Pin ${text}`,
    icon: <QuickChipIcon text={text} />,
    run: () => togglePin(text),
    toggle: {
      label: `Remove ${text}`,
      pressed: false,
      glyph: <CloseIcon size={12} />,
      run: () => removeReply(text),
    },
  };
}

function SlidersIcon(): ReactElement {
  return (
    <svg
      viewBox="0 0 16 16"
      width="16"
      height="16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.5"
      aria-hidden="true"
    >
      <path d="M2 5h7M12 5h2M2 11h2M7 11h7" />
      <circle cx="10.5" cy="5" r="1.5" />
      <circle cx="5.5" cy="11" r="1.5" />
    </svg>
  );
}

export function QuickEditMenu(props: {
  replies: readonly string[];
  pinned: readonly string[];
  onAdd(): void;
}): ReactElement {
  const [open, setOpen] = useState(false);
  const trigger = useRef<HTMLButtonElement>(null);
  const items: MenuItem[] = [
    ...props.replies.map((text) => replyItem(text, props.pinned.includes(text))),
    { id: "add", label: "Add reply", icon: <PlusGlyph />, run: props.onAdd },
  ];

  return (
    <>
      <Tooltip label="Your most sent replies. Pin or edit.">
        <button
          ref={trigger}
          type="button"
          className="quick-edit icon-button"
          aria-label="Edit your usual replies"
          aria-haspopup="menu"
          aria-expanded={open}
          onClick={() => setOpen(!open)}
        >
          <SlidersIcon />
        </button>
      </Tooltip>
      {open && (
        <Menu
          label="Your usual replies"
          items={items}
          anchor={trigger}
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
