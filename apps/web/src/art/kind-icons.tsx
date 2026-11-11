import type { ReactElement } from "react";

import { Icon } from "./icon.tsx";

type Size = { size?: number };

export function TerminalIcon(props: Size): ReactElement {
  return (
    <Icon size={props.size}>
      <path d="m4 17 6-6-6-6" />
      <path d="M12 19h8" />
    </Icon>
  );
}

export function PenIcon(props: Size): ReactElement {
  return (
    <Icon size={props.size}>
      <path d="M12 20h9" />
      <path d="M16.4 3.6a2.1 2.1 0 0 1 3 3L7.5 18.5 3 20l1.5-4.5z" />
    </Icon>
  );
}

export function EyeIcon(props: Size): ReactElement {
  return (
    <Icon size={props.size}>
      <path d="M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7-10-7-10-7z" />
      <circle cx="12" cy="12" r="3" />
    </Icon>
  );
}

export function GlobeIcon(props: Size): ReactElement {
  return (
    <Icon size={props.size}>
      <circle cx="12" cy="12" r="9" />
      <path d="M3 12h18" />
      <path d="M12 3a14 14 0 0 1 0 18 14 14 0 0 1 0-18z" />
    </Icon>
  );
}

export function WrenchIcon(props: Size): ReactElement {
  return (
    <Icon size={props.size}>
      <path d="M14.7 6.3a4 4 0 0 0 5 5L21 12.6a1 1 0 0 1 0 1.4l-6.6 6.6a2 2 0 0 1-2.8 0L3.4 12.4a2 2 0 0 1 0-2.8L10 3a1 1 0 0 1 1.4 0z" />
    </Icon>
  );
}

export function HammerIcon(props: Size): ReactElement {
  return (
    <Icon size={props.size}>
      <path d="m15 12-8.4 8.4a2.1 2.1 0 0 1-3-3L12 9" />
      <path d="M17.6 15 22 10.6l-3.4-3.4L14 4.6l-1.5 1.5 2.4 2.4z" />
    </Icon>
  );
}

export function BrainIcon(props: Size): ReactElement {
  return (
    <Icon size={props.size}>
      <path d="M9 4a3 3 0 0 0-3 3 3 3 0 0 0-2 5 3 3 0 0 0 2 5 3 3 0 0 0 6 1V4a3 3 0 0 0-3 0z" />
      <path d="M15 4a3 3 0 0 1 3 3 3 3 0 0 1 2 5 3 3 0 0 1-2 5 3 3 0 0 1-6 1" />
    </Icon>
  );
}

export function BotIcon(props: Size): ReactElement {
  return (
    <Icon size={props.size}>
      <rect x="4" y="8" width="16" height="12" rx="3" />
      <path d="M12 8V4" />
      <path d="M9 13v2" />
      <path d="M15 13v2" />
    </Icon>
  );
}

export function PlanIcon(props: Size): ReactElement {
  return (
    <Icon size={props.size}>
      <path d="M9 11H4a1 1 0 0 0-1 1v5a1 1 0 0 0 1 1h5" />
      <path d="M9 6h10a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1H9z" />
      <path d="M13 10v4" />
      <path d="M16 10v4" />
    </Icon>
  );
}

export function StopSquareIcon(props: Size): ReactElement {
  return (
    <Icon size={props.size}>
      <rect x="6" y="6" width="12" height="12" rx="1.5" />
    </Icon>
  );
}
