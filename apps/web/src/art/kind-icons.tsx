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
