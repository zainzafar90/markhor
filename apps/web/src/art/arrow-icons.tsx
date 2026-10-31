import type { ReactElement } from "react";

import { Icon } from "./icon.tsx";

const ROTATION = { up: 0, right: 90, down: 180, left: 270 } as const;

export type ArrowDirection = keyof typeof ROTATION;

export function ArrowIcon(props: { to: ArrowDirection; size?: number }): ReactElement {
  return (
    <Icon size={props.size ?? 12}>
      <g transform={`rotate(${ROTATION[props.to]} 12 12)`}>
        <path d="M12 19V5M6 11l6-6 6 6" />
      </g>
    </Icon>
  );
}

/* opens outside the app */
export function ExternalIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size ?? 12}>
      <path d="M7 17 17 7M9 7h8v8" />
    </Icon>
  );
}

export function RefreshIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size ?? 14}>
      <path d="M20 11a8 8 0 1 0-2.3 6.3M20 5v6h-6" />
    </Icon>
  );
}
