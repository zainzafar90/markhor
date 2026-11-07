import { useState, type ReactElement, type ReactNode } from "react";

import "./details.css";

/* storage can throw in private windows */
function readOpen(key: string, startOpen: boolean): boolean {
  try {
    const stored = window.localStorage.getItem(key);

    return stored === null ? startOpen : stored === "open";
  } catch {
    return startOpen;
  }
}

function writeOpen(key: string, open: boolean): void {
  try {
    window.localStorage.setItem(key, open ? "open" : "closed");
  } catch (error) {
    console.warn("markhor: details fold state not saved", error);
  }
}

/* a section that folds and remembers per device */
export function DetailsFold(props: {
  title: string;
  storageKey: string;
  startOpen: boolean;
  children: ReactNode;
}): ReactElement {
  const { storageKey, startOpen } = props;
  const [open, setOpen] = useState(() => readOpen(storageKey, startOpen));

  return (
    <section className="details-section details-fold" data-open={open}>
      <button
        type="button"
        className="details-label details-fold-head"
        aria-expanded={open}
        onClick={() => {
          writeOpen(storageKey, !open);
          setOpen(!open);
        }}
      >
        <span>{props.title}</span>
        <span className="details-chevron" aria-hidden="true" />
      </button>
      {open && <div className="details-fold-body">{props.children}</div>}
    </section>
  );
}
