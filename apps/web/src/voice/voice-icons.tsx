import type { ReactElement } from "react";

import { Icon } from "../art/icon.tsx";

const SIZE = 14;

export function SpeakerIcon(): ReactElement {
  return (
    <Icon size={SIZE}>
      <path d="M11 5 6 9H3v6h3l5 4z" />
      <path d="M15.5 8.5a5 5 0 0 1 0 7" />
      <path d="M18.5 5.5a9 9 0 0 1 0 13" />
    </Icon>
  );
}

export function PauseIcon(): ReactElement {
  return (
    <Icon size={SIZE}>
      <path d="M9 5v14M15 5v14" />
    </Icon>
  );
}

export function ResumeIcon(): ReactElement {
  return (
    <Icon size={SIZE}>
      <path d="M7 4.5v15l12-7.5z" />
    </Icon>
  );
}

export function NextIcon(): ReactElement {
  return (
    <Icon size={SIZE}>
      <path d="M5 5v14l10-7z" />
      <path d="M19 5v14" />
    </Icon>
  );
}

export function WaveIcon(props: { size?: number }): ReactElement {
  return (
    <Icon size={props.size ?? SIZE}>
      <path d="M4 10v4M8 7v10M12 4v16M16 8v8M20 11v2" />
    </Icon>
  );
}

export function StopIcon(): ReactElement {
  return (
    <Icon size={SIZE}>
      <rect x="6" y="6" width="12" height="12" rx="1.5" />
    </Icon>
  );
}
