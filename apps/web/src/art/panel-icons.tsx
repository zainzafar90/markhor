import type { ReactElement } from "react";

import { Icon } from "./icon.tsx";

export function DetailsIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <rect x="3.5" y="3.5" width="17" height="17" rx="4" />
      <path d="M8 9h.01M8 15h.01M11.5 9H16M11.5 15H15" />
    </Icon>
  );
}

export function TerminalIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <path d="M5 8l4 4-4 4M12 17h7" />
    </Icon>
  );
}

export function DiffIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <rect x="3.5" y="3.5" width="17" height="17" rx="4" />
      <path d="M12 7.5v6M9 10.5h6M9 16h6" />
    </Icon>
  );
}

export function GlobeIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <circle cx="12" cy="12" r="9" />
      <path d="M3 12h18M12 3c2.5 2.5 3.5 5.5 3.5 9s-1 6.5-3.5 9c-2.5-2.5-3.5-5.5-3.5-9s1-6.5 3.5-9z" />
    </Icon>
  );
}

export function CanvasIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <rect x="3.5" y="4" width="7.5" height="6" rx="1.5" />
      <rect x="13" y="4" width="7.5" height="6" rx="1.5" />
      <rect x="3.5" y="13" width="7.5" height="7" rx="1.5" />
      <rect x="13" y="13" width="7.5" height="7" rx="1.5" />
    </Icon>
  );
}

export function PlusIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <path d="M12 5v14M5 12h14" />
    </Icon>
  );
}

export function SplitIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size}>
      <rect x="4" y="5" width="16" height="14" rx="2" />
      <path d="M12 5v14" />
    </Icon>
  );
}
