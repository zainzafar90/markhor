import type { ReactElement } from "react";

const TONE: Record<string, string> = {
  ping: "var(--accent-tint)",
  continue: "var(--tone-blue)",
  "commit and push": "var(--tone-amber)",
  "run the tests": "var(--tone-green)",
};

const PATH: Record<string, ReactElement> = {
  ping: (
    <>
      <circle cx="8" cy="8" r="1.5" fill="currentColor" />
      <path d="M4.5 4.5a5 5 0 0 0 0 7M11.5 4.5a5 5 0 0 1 0 7" />
    </>
  ),
  continue: <path d="M4.5 3v10l8-5z" fill="currentColor" />,
  "commit and push": (
    <>
      <circle cx="8" cy="8" r="2.8" />
      <path d="M1.5 8h3.7M10.8 8h3.7" />
    </>
  ),
  "run the tests": <path d="m3 8.5 3.2 3.2L13 4.8" />,
};

const PLAIN = <path d="M3 4.5h10M3 8h10M3 11.5h6" />;

/* known defaults get a colour; the rest stay neutral */
export function QuickChipIcon(props: { text: string }): ReactElement {
  const tone = TONE[props.text];

  return (
    <svg
      viewBox="0 0 16 16"
      width="13"
      height="13"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.6"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      style={{ color: tone ?? "var(--text-faint)" }}
    >
      {PATH[props.text] ?? PLAIN}
    </svg>
  );
}
