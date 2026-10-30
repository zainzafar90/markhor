import { useState, type ReactElement, type ReactNode } from "react";

import "./details.css";

const STORAGE_KEY = "markhor.details.session-open";

/* storage can throw in private windows; it's a convenience */
function readOpen(): boolean {
  try {
    return window.localStorage.getItem(STORAGE_KEY) === "open";
  } catch {
    return false;
  }
}

function writeOpen(open: boolean): void {
  try {
    window.localStorage.setItem(STORAGE_KEY, open ? "open" : "closed");
  } catch (error) {
    console.warn("markhor: details fold state not saved", error);
  }
}

/* a section that starts folded and remembers */
export function DetailsFold(props: { title: string; children: ReactNode }): ReactElement {
  const [open, setOpen] = useState(readOpen);

  return (
    <section className="details-section details-fold" data-open={open}>
      <button
        type="button"
        className="details-label details-fold-head"
        aria-expanded={open}
        onClick={() => {
          writeOpen(!open);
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
