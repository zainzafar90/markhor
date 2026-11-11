/* 16px line icons; colour from currentColor */
import type { ReactElement, ReactNode } from "react";

function Line(props: { children: ReactNode }): ReactElement {
  return (
    <svg
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.5"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {props.children}
    </svg>
  );
}

export function RefreshIcon(): ReactElement {
  return (
    <Line>
      <path d="M13 8a5 5 0 1 1-1.6-3.7M13 2.5v2.5h-2.5" />
    </Line>
  );
}

export function UpdateIcon(): ReactElement {
  return (
    <Line>
      <path d="M8 11V3M4.8 6 8 2.8 11.2 6M3 13h10" />
    </Line>
  );
}

export function DetailsIcon(): ReactElement {
  return (
    <Line>
      <path d="m4 6 4 4 4-4" />
    </Line>
  );
}

export function RenameIcon(): ReactElement {
  return (
    <Line>
      <path d="M10.5 2.5l3 3L5.5 13.5l-3.5.5.5-3.5z" />
    </Line>
  );
}

export function PlayIcon(): ReactElement {
  return (
    <Line>
      <path d="M5 3.5v9l7-4.5z" />
    </Line>
  );
}

export function MoreIcon(): ReactElement {
  return (
    <Line>
      <circle cx="3.5" cy="8" r=".6" />
      <circle cx="8" cy="8" r=".6" />
      <circle cx="12.5" cy="8" r=".6" />
    </Line>
  );
}

export function CopyIcon(): ReactElement {
  return (
    <Line>
      <rect x="5.5" y="5.5" width="8" height="8" rx="1.5" />
      <path d="M10.5 3.5v-1h-8v8h1" />
    </Line>
  );
}

export function TrashIcon(): ReactElement {
  return (
    <Line>
      <path d="M2.5 4.5h11M6 4.5V3h4v1.5M4 4.5l.6 8.5h6.8l.6-8.5M6.8 7v4M9.2 7v4" />
    </Line>
  );
}

export function PlusIcon(): ReactElement {
  return (
    <Line>
      <path d="M8 3v10M3 8h10" />
    </Line>
  );
}

export function CheckIcon(): ReactElement {
  return (
    <Line>
      <path d="m3.5 8.5 3 3 6-7" />
    </Line>
  );
}
