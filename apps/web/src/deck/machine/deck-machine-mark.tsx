import { useEffect, useLayoutEffect, useRef, useState, type ReactElement } from "react";
import { createPortal } from "react-dom";

import { ServerIcon } from "../../art/details-icons.tsx";
import { MachineIcon } from "../../art/icon.tsx";
import { Tooltip } from "../../ui/tooltip.tsx";
import { placeElement } from "../../ui/placement.ts";
import "./deck-machine-mark.css";
import { machineKind, machineNote } from "./deck-machine-kind.ts";

const NOTE_MS = 2_500;

export function MachineGlyph(props: { label: string; size: number }): ReactElement {
  return machineKind(props.label) === "personal" ? (
    <MachineIcon size={props.size} />
  ) : (
    <ServerIcon size={props.size} />
  );
}

/* click shows machine; never opens chat */
export function DeckMachineMark(props: { label: string }): ReactElement {
  const host = useRef<HTMLSpanElement>(null);
  const note = useRef<HTMLDivElement>(null);
  const [open, setOpen] = useState(false);
  const text = machineNote(props.label);

  useLayoutEffect(() => {
    if (open && note.current && host.current) {
      placeElement(note.current, host.current, { align: "center", gap: 6 });
    }
  }, [open]);

  useEffect(() => {
    if (!open) {
      return;
    }

    const timer = window.setTimeout(() => setOpen(false), NOTE_MS);
    const close = (): void => setOpen(false);

    window.addEventListener("pointerdown", close, true);
    window.addEventListener("scroll", close, true);

    return () => {
      window.clearTimeout(timer);
      window.removeEventListener("pointerdown", close, true);
      window.removeEventListener("scroll", close, true);
    };
  }, [open]);

  return (
    <Tooltip label={text}>
      <span
        ref={host}
        className="deck-machine-mark"
        role="img"
        aria-label={text}
        onClick={(event) => {
          event.stopPropagation();
          setOpen(true);
        }}
      >
        <MachineGlyph label={props.label} size={12} />
        {open &&
          createPortal(
            <div ref={note} className="tip" role="status">
              {text}
            </div>,
            document.body,
          )}
      </span>
    </Tooltip>
  );
}
