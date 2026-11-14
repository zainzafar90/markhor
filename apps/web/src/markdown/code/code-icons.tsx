import type { ReactElement, ReactNode } from "react";

function Icon(props: { children: ReactNode }): ReactElement {
  return (
    <svg
      className="code-icon"
      aria-hidden="true"
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.5"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      {props.children}
    </svg>
  );
}

export function PlayIcon(): ReactElement {
  return (
    <Icon>
      <path d="M5 3.5v9l7-4.5z" />
    </Icon>
  );
}

export function CopyIcon(): ReactElement {
  return (
    <Icon>
      <rect x="5.5" y="5.5" width="8" height="8" rx="1.5" />
      <path d="M10.5 3.5v-.5a1 1 0 0 0-1-1h-6a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h.5" />
    </Icon>
  );
}

export function TerminalIcon(): ReactElement {
  return (
    <Icon>
      <path d="M3 4.5l3.5 3.5L3 11.5" />
      <path d="M8.5 12h4.5" />
    </Icon>
  );
}

export function CheckIcon(): ReactElement {
  return (
    <Icon>
      <path d="M3.5 8.5l3 3 6-7" />
    </Icon>
  );
}

export function LinesIcon(): ReactElement {
  return (
    <Icon>
      <path d="M2.5 4h2M2.5 8h2M2.5 12h2M7 4h6.5M7 8h6.5M7 12h6.5" />
    </Icon>
  );
}

export function WrapIcon(): ReactElement {
  return (
    <Icon>
      <path d="M2.5 4h11M2.5 12h4M2.5 8h9a2 2 0 0 1 0 4H10" />
      <path d="M11.5 10.5L10 12l1.5 1.5" />
    </Icon>
  );
}

export function ExpandIcon(): ReactElement {
  return (
    <Icon>
      <path d="M9.5 2.5h4v4M13.5 2.5L9 7M6.5 13.5h-4v-4M2.5 13.5L7 9" />
    </Icon>
  );
}
