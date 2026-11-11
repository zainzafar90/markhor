import type { ReactElement, ReactNode } from "react";

/* 20px line icons on a panel tile */
function Tile(props: { children: ReactNode }): ReactElement {
  return (
    <svg
      viewBox="0 0 20 20"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.6"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {props.children}
    </svg>
  );
}

export function ComputerIcon(): ReactElement {
  return (
    <Tile>
      <rect x="4" y="4.5" width="12" height="8" rx="1.5" />
      <path d="M2.5 15.5h15" />
    </Tile>
  );
}

export function ServerIcon(): ReactElement {
  return (
    <Tile>
      <rect x="3.5" y="4" width="13" height="5" rx="1.5" />
      <rect x="3.5" y="11" width="13" height="5" rx="1.5" />
      <path d="M6.5 6.5h.1M6.5 13.5h.1" />
    </Tile>
  );
}

export function PhoneIcon(): ReactElement {
  return (
    <Tile>
      <rect x="6" y="2.5" width="8" height="15" rx="2" />
      <path d="M9 15h2" />
    </Tile>
  );
}

export function TabletIcon(): ReactElement {
  return (
    <Tile>
      <rect x="4" y="2.5" width="12" height="15" rx="2" />
      <path d="M9 15h2" />
    </Tile>
  );
}

export function TailnetIcon(): ReactElement {
  return (
    <svg viewBox="0 0 20 20" fill="currentColor" aria-hidden="true">
      <circle cx="5" cy="10" r="1.8" />
      <circle cx="10" cy="10" r="1.8" />
      <circle cx="15" cy="10" r="1.8" />
      <circle cx="10" cy="15" r="1.8" />
      <g opacity=".35">
        <circle cx="5" cy="5" r="1.8" />
        <circle cx="10" cy="5" r="1.8" />
        <circle cx="15" cy="5" r="1.8" />
        <circle cx="5" cy="15" r="1.8" />
        <circle cx="15" cy="15" r="1.8" />
      </g>
    </svg>
  );
}
