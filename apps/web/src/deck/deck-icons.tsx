import type { ReactElement, ReactNode } from "react";

function Glyph(props: { size: number; children: ReactNode }): ReactElement {
  return (
    <svg
      viewBox="0 0 16 16"
      width={props.size}
      height={props.size}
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

export function DeckSearchIcon(): ReactElement {
  return (
    <Glyph size={15}>
      <circle cx="7" cy="7" r="4.75" />
      <path d="m10.5 10.5 3.5 3.5" />
    </Glyph>
  );
}

export function DeckPlusIcon(): ReactElement {
  return (
    <Glyph size={15}>
      <path d="M8 3v10M3 8h10" />
    </Glyph>
  );
}

export function DeckLayersIcon(): ReactElement {
  return (
    <Glyph size={14}>
      <path d="M8 2 1.5 5.5 8 9l6.5-3.5zM1.5 8.5 8 12l6.5-3.5" />
    </Glyph>
  );
}

export function DeckFilterIcon(): ReactElement {
  return (
    <Glyph size={14}>
      <path d="M2.5 4h11M4.5 8h7M6.5 12h3" />
    </Glyph>
  );
}
