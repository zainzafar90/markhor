import { useState, type ReactElement } from "react";

const SUMMARY_LINES = 12;

export function ApprovalSummary(props: { text: string }): ReactElement {
  const [open, setOpen] = useState(false);
  const lines = props.text.split("\n");
  const long = lines.length > SUMMARY_LINES;
  const shown = long && !open ? lines.slice(0, SUMMARY_LINES).join("\n") : props.text;

  return (
    <>
      <pre className="approval-summary">{shown}</pre>
      {long && (
        <button
          type="button"
          className="link-button approval-more"
          aria-expanded={open}
          onClick={() => setOpen(!open)}
        >
          {open ? "Show less" : `Show all ${lines.length} lines`}
        </button>
      )}
    </>
  );
}
