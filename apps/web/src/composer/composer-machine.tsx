import type { ReactElement } from "react";

const LAPTOP = /mac|book|laptop|local|this/i;

function MachineIcon(props: { laptop: boolean }): ReactElement {
  return (
    <svg
      className="chip-icon"
      viewBox="0 0 16 16"
      width="12"
      height="12"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.5"
      aria-hidden="true"
    >
      {props.laptop ? (
        <>
          <rect x="3" y="3" width="10" height="7" rx="1" />
          <path d="M1.5 13h13" />
        </>
      ) : (
        <>
          <rect x="2.5" y="2.5" width="11" height="4.5" rx="1" />
          <rect x="2.5" y="9" width="11" height="4.5" rx="1" />
          <path d="M5 4.75h.01M5 11.25h.01" strokeLinecap="round" />
        </>
      )}
    </svg>
  );
}

/* desktop footer: where this chat runs */
export function ComposerMachine(props: { label: string }): ReactElement {
  return (
    <span className="composer-machine" title="Where this chat runs">
      <MachineIcon laptop={LAPTOP.test(props.label)} />
      {props.label}
    </span>
  );
}
