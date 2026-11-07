import type { ReactElement } from "react";

import { Icon } from "./icon.tsx";
import { PenIcon } from "./kind-icons.tsx";

export type ModeIconName = "lock" | "pen" | "sparkles" | "shield-off";

type Size = { size?: number };

function LockIcon(props: Size): ReactElement {
  return (
    <Icon size={props.size}>
      <rect x="4" y="11" width="16" height="10" rx="2" />
      <path d="M8 11V7a4 4 0 0 1 8 0v4" />
    </Icon>
  );
}

function SparklesIcon(props: Size): ReactElement {
  return (
    <Icon size={props.size}>
      <path d="M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8z" />
      <path d="M19 15l.7 2.3L22 18l-2.3.7L19 21l-.7-2.3L16 18l2.3-.7z" />
    </Icon>
  );
}

function ShieldOffIcon(props: Size): ReactElement {
  return (
    <Icon size={props.size}>
      <path d="M12 3l7 3v5c0 1.6-.4 3-1.1 4.3" />
      <path d="M5 6v5c0 5 3.4 8.4 7 10 1.2-.5 2.3-1.2 3.3-2.1" />
      <path d="M3 3l18 18" />
    </Icon>
  );
}

export function ModeIcon(props: { name: ModeIconName; size?: number }): ReactElement {
  switch (props.name) {
    case "lock": {
      return <LockIcon size={props.size} />;
    }
    case "pen": {
      return <PenIcon size={props.size} />;
    }
    case "sparkles": {
      return <SparklesIcon size={props.size} />;
    }
    case "shield-off": {
      return <ShieldOffIcon size={props.size} />;
    }
  }
}
