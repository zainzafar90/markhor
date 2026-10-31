import { useState, type ReactElement } from "react";

export function LearnMore(props: { summary: string; detail: string }): ReactElement {
  const [open, setOpen] = useState(false);

  return (
    <>
      {open ? props.detail : props.summary}{" "}
      <button
        type="button"
        className="link-button settings-learn"
        aria-expanded={open}
        onClick={() => setOpen(!open)}
      >
        {open ? "Less" : "Learn more"}
      </button>
    </>
  );
}
